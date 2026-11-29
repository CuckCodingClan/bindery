//! The command registry: defaults, user overrides and conflict detection.

use crate::chord::{Binding, Chord, ParseError, Platform};
use std::collections::BTreeMap;
use std::fmt;

/// The scope that is active everywhere. It conflicts with every other scope.
pub const GLOBAL: &str = "global";

/// An action the user can bind keys to. Commands are plain data, so a program
/// keeps its own enum and maps it to and from `id`.
#[derive(Clone, PartialEq, Debug)]
pub struct Command {
    /// Stable identifier stored in user files, e.g. `"file.save"`. Never rename it.
    pub id: String,
    /// Name shown in the editor.
    pub name: String,
    /// Group shown in the editor, e.g. `"File"`.
    pub group: String,
    /// Where the command is active, e.g. `"global"` or `"graph-editor"`.
    pub scope: String,
    /// Bindings used until the user changes them.
    pub defaults: Vec<Binding>,
    /// A fixed command is listed but cannot be rebound (for example Escape to cancel).
    pub locked: bool,
}

impl Command {
    /// Builds a command in the `global` scope. Panics if a default does not parse,
    /// because defaults are written by the program author, not the user.
    pub fn new(id: &str, name: &str, group: &str, defaults: &[&str]) -> Command {
        Command {
            id: id.to_string(),
            name: name.to_string(),
            group: group.to_string(),
            scope: GLOBAL.to_string(),
            defaults: defaults.iter().map(|s| Binding::parse(s).unwrap_or_else(|e| panic!("default `{s}` of `{id}`: {e}"))).collect(),
            locked: false,
        }
    }

    pub fn scope(mut self, scope: &str) -> Command {
        self.scope = scope.to_string();
        self
    }

    pub fn locked(mut self) -> Command {
        self.locked = true;
        self
    }
}

/// Two commands want the same keys in scopes that can be active together.
#[derive(Clone, PartialEq, Debug)]
pub struct Conflict {
    /// The shared keys, with `Mod` already resolved for the platform.
    pub binding: Binding,
    pub commands: Vec<String>,
}

#[derive(Clone, PartialEq, Debug)]
pub enum Error {
    UnknownCommand(String),
    Locked(String),
    Parse(ParseError),
    /// Only with the `json` feature.
    Format(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::UnknownCommand(id) => write!(f, "unknown command `{id}`"),
            Error::Locked(id) => write!(f, "command `{id}` cannot be rebound"),
            Error::Parse(e) => e.fmt(f),
            Error::Format(m) => write!(f, "bad keymap file: {m}"),
        }
    }
}

impl std::error::Error for Error {}

impl From<ParseError> for Error {
    fn from(e: ParseError) -> Error {
        Error::Parse(e)
    }
}

fn scopes_overlap(a: &str, b: &str) -> bool {
    a == b || a == GLOBAL || b == GLOBAL
}

/// All commands plus the user's overrides.
///
/// An override replaces a command's defaults completely. An override with no
/// bindings means the user unbound the command.
#[derive(Clone, Debug)]
pub struct Keymap {
    platform: Platform,
    commands: Vec<Command>,
    overrides: BTreeMap<String, Vec<Binding>>,
}

impl Keymap {
    pub fn new() -> Keymap {
        Keymap::with_platform(Platform::current())
    }

    pub fn with_platform(platform: Platform) -> Keymap {
        Keymap { platform, commands: Vec::new(), overrides: BTreeMap::new() }
    }

    pub fn platform(&self) -> Platform {
        self.platform
    }

    /// Adds a command. A command with the same id replaces the old one.
    pub fn register(&mut self, command: Command) {
        match self.commands.iter_mut().find(|c| c.id == command.id) {
            Some(slot) => *slot = command,
            None => self.commands.push(command),
        }
    }

    pub fn commands(&self) -> &[Command] {
        &self.commands
    }

    pub fn command(&self, id: &str) -> Option<&Command> {
        self.commands.iter().find(|c| c.id == id)
    }

    fn require(&self, id: &str) -> Result<&Command, Error> {
        self.command(id).ok_or_else(|| Error::UnknownCommand(id.to_string()))
    }

    /// The bindings in effect: the user's if set, otherwise the defaults.
    pub fn bindings(&self, id: &str) -> &[Binding] {
        match (self.overrides.get(id), self.command(id)) {
            (Some(o), Some(_)) => o,
            (None, Some(c)) => &c.defaults,
            _ => &[],
        }
    }

    pub fn is_customized(&self, id: &str) -> bool {
        self.overrides.contains_key(id)
    }

    /// Replaces a command's bindings. An empty list unbinds it.
    pub fn set(&mut self, id: &str, bindings: Vec<Binding>) -> Result<(), Error> {
        let c = self.require(id)?;
        if c.locked {
            return Err(Error::Locked(id.to_string()));
        }
        if bindings == c.defaults {
            self.overrides.remove(id);
        } else {
            self.overrides.insert(id.to_string(), bindings);
        }
        Ok(())
    }

    /// Like [`set`](Keymap::set), from strings such as `"Mod+Shift+S"`.
    pub fn set_str(&mut self, id: &str, bindings: &[&str]) -> Result<(), Error> {
        let parsed = bindings.iter().map(|s| Binding::parse(s)).collect::<Result<Vec<_>, _>>()?;
        self.set(id, parsed)
    }

    /// Restores a command's defaults.
    pub fn reset(&mut self, id: &str) {
        self.overrides.remove(id);
    }

    pub fn reset_all(&mut self) {
        self.overrides.clear();
    }

    /// Commands whose bindings overlap `binding` (equal, or one is the start of
    /// the other, which would make the longer one unreachable), ignoring `except`.
    /// Use it while the user records a key, to warn before saving.
    pub fn clashes(&self, binding: &Binding, scope: &str, except: Option<&str>) -> Vec<&Command> {
        let p = self.platform;
        let b = binding.resolve(p);
        self.commands
            .iter()
            .filter(|c| Some(c.id.as_str()) != except && scopes_overlap(&c.scope, scope))
            .filter(|c| {
                self.bindings(&c.id).iter().any(|o| {
                    let o = o.resolve(p);
                    o.starts_with(&b) || b.starts_with(&o)
                })
            })
            .collect()
    }

    /// Every conflict in the current keymap, after resolving `Mod` for the platform.
    pub fn conflicts(&self) -> Vec<Conflict> {
        let p = self.platform;
        // Overlapping bindings always share their first chord, so only those are compared.
        let mut groups: BTreeMap<Chord, Vec<(usize, Binding)>> = BTreeMap::new();
        for (i, c) in self.commands.iter().enumerate() {
            for b in self.bindings(&c.id) {
                let r = b.resolve(p);
                groups.entry(r.chords()[0]).or_default().push((i, r));
            }
        }
        let mut found: Vec<Conflict> = Vec::new();
        for entries in groups.values() {
            for (n, (i, x)) in entries.iter().enumerate() {
                for (j, y) in &entries[n + 1..] {
                    let (a, b) = (&self.commands[*i], &self.commands[*j]);
                    if i == j || !scopes_overlap(&a.scope, &b.scope) || !(x.starts_with(y) || y.starts_with(x)) {
                        continue;
                    }
                    let shown = if x.chords().len() <= y.chords().len() { x } else { y };
                    match found.iter_mut().find(|c| &c.binding == shown) {
                        Some(c) => {
                            for id in [&a.id, &b.id] {
                                if !c.commands.contains(id) {
                                    c.commands.push(id.clone());
                                }
                            }
                        }
                        None => found.push(Conflict { binding: shown.clone(), commands: vec![a.id.clone(), b.id.clone()] }),
                    }
                }
            }
        }
        found
    }

    /// Removes from every other command the bindings that overlap `binding`, so
    /// `binding` can be given to one command without a conflict. Returns the ids
    /// that lost a binding. If one of them is locked, nothing is changed.
    pub fn unbind_clashes(&mut self, binding: &Binding, scope: &str, except: Option<&str>) -> Result<Vec<String>, Error> {
        let p = self.platform;
        let b = binding.resolve(p);
        let clashing = self.clashes(binding, scope, except);
        if let Some(locked) = clashing.iter().find(|c| c.locked) {
            return Err(Error::Locked(locked.id.clone()));
        }
        let ids: Vec<String> = clashing.iter().map(|c| c.id.clone()).collect();
        for id in &ids {
            let kept: Vec<Binding> = self
                .bindings(id)
                .iter()
                .filter(|o| {
                    let o = o.resolve(p);
                    !(o.starts_with(&b) || b.starts_with(&o))
                })
                .cloned()
                .collect();
            self.set(id, kept)?;
        }
        Ok(ids)
    }

    /// Finds the command a complete key sequence triggers in `active_scope`.
    /// Commands in a more specific scope win over `global`.
    pub fn lookup(&self, sequence: &Binding, active_scope: &str) -> Option<&Command> {
        let p = self.platform;
        let want = sequence.resolve(p);
        let hit = |scope_ok: &dyn Fn(&Command) -> bool| {
            self.commands.iter().find(|c| scope_ok(c) && self.bindings(&c.id).iter().any(|b| b.resolve(p) == want))
        };
        hit(&|c| c.scope == active_scope && c.scope != GLOBAL).or_else(|| hit(&|c| c.scope == GLOBAL))
    }

    /// The user's overrides, by command id.
    pub fn overrides(&self) -> &BTreeMap<String, Vec<Binding>> {
        &self.overrides
    }

    /// Replaces the user's overrides. Unknown ids are skipped and returned, so a
    /// file from a newer version of the program still loads.
    pub fn set_overrides(&mut self, overrides: BTreeMap<String, Vec<Binding>>) -> Vec<String> {
        self.overrides.clear();
        let mut skipped = Vec::new();
        for (id, b) in overrides {
            if self.set(&id, b).is_err() {
                skipped.push(id);
            }
        }
        skipped
    }

    /// Writes the overrides as JSON: `{"version":1,"overrides":{"file.save":["Mod+S"]}}`.
    #[cfg(feature = "json")]
    pub fn to_json(&self) -> String {
        use serde_json::{json, Map, Value};
        let mut o = Map::new();
        for (id, b) in &self.overrides {
            o.insert(id.clone(), Value::Array(b.iter().map(|x| Value::String(x.to_string())).collect()));
        }
        serde_json::to_string_pretty(&json!({ "version": 1, "overrides": o })).unwrap_or_default()
    }

    /// Loads overrides written by [`to_json`](Keymap::to_json). Returns the ids that
    /// are not registered. On error the keymap is unchanged.
    #[cfg(feature = "json")]
    pub fn load_json(&mut self, text: &str) -> Result<Vec<String>, Error> {
        use serde_json::Value;
        let v: Value = serde_json::from_str(text).map_err(|e| Error::Format(e.to_string()))?;
        match v.get("version").and_then(Value::as_u64) {
            Some(1) => {}
            Some(n) => return Err(Error::Format(format!("unsupported version {n}"))),
            None => return Err(Error::Format("missing version".into())),
        }
        let map = v.get("overrides").and_then(Value::as_object).ok_or_else(|| Error::Format("missing overrides".into()))?;
        let mut parsed = BTreeMap::new();
        for (id, list) in map {
            let list = list.as_array().ok_or_else(|| Error::Format(format!("`{id}` is not a list")))?;
            let mut bindings = Vec::new();
            for item in list {
                let s = item.as_str().ok_or_else(|| Error::Format(format!("`{id}` has a non-string binding")))?;
                bindings.push(Binding::parse(s)?);
            }
            parsed.insert(id.clone(), bindings);
        }
        Ok(self.set_overrides(parsed))
    }
}

impl Default for Keymap {
    fn default() -> Keymap {
        Keymap::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn demo() -> Keymap {
        let mut k = Keymap::with_platform(Platform::Other);
        k.register(Command::new("file.save", "Save", "File", &["Mod+S"]));
        k.register(Command::new("file.save_as", "Save As", "File", &["Mod+Shift+S"]));
        k.register(Command::new("view.fit", "Fit", "View", &["Mod+0", "F"]));
        k.register(Command::new("graph.frame", "Frame all", "Graph", &["F"]).scope("graph"));
        k.register(Command::new("ui.cancel", "Cancel", "UI", &["Escape"]).locked());
        k
    }

    #[test]
    fn defaults_then_override_then_reset() {
        let mut k = demo();
        assert_eq!(k.bindings("file.save")[0].to_string(), "Mod+S");
        k.set_str("file.save", &["Mod+Alt+S", "F2"]).unwrap();
        assert!(k.is_customized("file.save"));
        assert_eq!(k.bindings("file.save").len(), 2);
        k.reset("file.save");
        assert!(!k.is_customized("file.save"));
        assert_eq!(k.bindings("file.save")[0].to_string(), "Mod+S");
    }

    #[test]
    fn setting_the_defaults_is_not_an_override() {
        let mut k = demo();
        k.set_str("file.save", &["Mod+S"]).unwrap();
        assert!(!k.is_customized("file.save"));
    }

    #[test]
    fn unbinding_and_errors() {
        let mut k = demo();
        k.set("file.save", vec![]).unwrap();
        assert!(k.bindings("file.save").is_empty());
        assert_eq!(k.set("nope", vec![]), Err(Error::UnknownCommand("nope".into())));
        assert_eq!(k.set_str("ui.cancel", &["Q"]), Err(Error::Locked("ui.cancel".into())));
        assert!(matches!(k.set_str("file.save", &["Hyper+S"]), Err(Error::Parse(_))));
    }

    #[test]
    fn detects_conflicts_across_overlapping_scopes() {
        let k = demo();
        // `F` is bound in global (view.fit) and in scope `graph`; global overlaps everything.
        let c = k.conflicts();
        assert_eq!(c.len(), 1);
        assert_eq!(c[0].binding.to_string(), "F");
        assert_eq!(c[0].commands, vec!["view.fit".to_string(), "graph.frame".to_string()]);
    }

    #[test]
    fn different_scopes_do_not_conflict() {
        let mut k = demo();
        k.register(Command::new("a", "A", "X", &["G"]).scope("one"));
        k.register(Command::new("b", "B", "X", &["G"]).scope("two"));
        assert!(k.conflicts().iter().all(|c| c.binding.to_string() != "G"));
    }

    #[test]
    fn mod_conflicts_with_the_concrete_modifier() {
        let mut k = demo();
        k.register(Command::new("x", "X", "X", &["Ctrl+S"]));
        let c = k.conflicts();
        assert!(c.iter().any(|c| c.commands.contains(&"x".to_string()) && c.commands.contains(&"file.save".to_string())));
        // On macOS `Mod` is Cmd, so `Ctrl+S` no longer collides.
        let mut mac = Keymap::with_platform(Platform::Mac);
        mac.register(Command::new("file.save", "Save", "File", &["Mod+S"]));
        mac.register(Command::new("x", "X", "X", &["Ctrl+S"]));
        assert!(mac.conflicts().is_empty());
    }

    #[test]
    fn a_sequence_prefix_shadows_the_longer_binding() {
        let mut k = demo();
        k.register(Command::new("seq", "Seq", "X", &["Mod+K, Mod+C"]));
        k.register(Command::new("k", "K", "X", &["Mod+K"]));
        // Conflicts report the resolved keys: `Mod` is Ctrl on this platform.
        assert!(k.conflicts().iter().any(|c| c.binding.to_string() == "Ctrl+K"));
    }

    #[test]
    fn clashes_for_a_recorded_key() {
        let k = demo();
        let rec = Binding::parse("Mod+S").unwrap();
        let hits = k.clashes(&rec, GLOBAL, Some("file.save"));
        assert!(hits.is_empty());
        let hits = k.clashes(&rec, GLOBAL, None);
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].id, "file.save");
    }

    #[test]
    fn unbind_clashes_takes_the_key_from_other_commands() {
        let mut k = demo();
        let f = Binding::parse("F").unwrap();
        let lost = k.unbind_clashes(&f, "graph", Some("graph.frame")).unwrap();
        assert_eq!(lost, vec!["view.fit".to_string()]);
        // Only the overlapping binding went; the other one stays.
        assert_eq!(k.bindings("view.fit").len(), 1);
        assert_eq!(k.bindings("view.fit")[0].to_string(), "Mod+0");
        assert!(k.conflicts().is_empty());
    }

    #[test]
    fn unbind_clashes_changes_nothing_if_a_command_is_locked() {
        let mut k = demo();
        k.set_str("file.save", &["Mod+S", "Escape"]).unwrap();
        let before = k.overrides().clone();
        let esc = Binding::parse("Escape").unwrap();
        assert_eq!(k.unbind_clashes(&esc, GLOBAL, Some("view.fit")), Err(Error::Locked("ui.cancel".into())));
        assert_eq!(k.overrides(), &before);
    }

    #[test]
    fn lookup_prefers_the_active_scope() {
        let k = demo();
        let f = Binding::parse("F").unwrap();
        assert_eq!(k.lookup(&f, "graph").unwrap().id, "graph.frame");
        assert_eq!(k.lookup(&f, "elsewhere").unwrap().id, "view.fit");
        assert!(k.lookup(&Binding::parse("Q").unwrap(), GLOBAL).is_none());
    }

    #[cfg(feature = "json")]
    #[test]
    fn json_roundtrip_and_errors() {
        let mut k = demo();
        k.set_str("file.save", &["Mod+Alt+S"]).unwrap();
        k.set("view.fit", vec![]).unwrap();
        let text = k.to_json();
        let mut k2 = demo();
        assert!(k2.load_json(&text).unwrap().is_empty());
        assert_eq!(k2.overrides(), k.overrides());

        let future = r#"{"version":1,"overrides":{"removed.command":["Q"],"file.save":["F2"]}}"#;
        assert_eq!(k2.load_json(future).unwrap(), vec!["removed.command".to_string()]);
        assert_eq!(k2.bindings("file.save")[0].to_string(), "F2");

        let before = k2.overrides().clone();
        assert!(k2.load_json("not json").is_err());
        assert!(k2.load_json(r#"{"version":2,"overrides":{}}"#).is_err());
        assert!(k2.load_json(r#"{"version":1,"overrides":{"file.save":["Hyper+S"]}}"#).is_err());
        assert_eq!(k2.overrides(), &before);
    }
}
