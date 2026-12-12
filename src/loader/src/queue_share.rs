use std::collections::HashSet;
use std::io::{Read, Write};

use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::layouts::{Layout, Layouts};
use crate::queue::{
    Entry, FirstDue, MAX_ENTRIES, MAX_MINUTES, OnChange, Queue, Routine, WhenFinished,
};

pub const PREFIX: &str = "VQ1:";
const MAX_CODE: usize = 512 * 1024;
const MAX_JSON: u64 = 4 * 1024 * 1024;
const MAX_TEXT: usize = 200;
const MAX_LAYOUTS: usize = 500;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Part {
    Queued,
    Routines,
    All,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Queued {
    pub entries: Vec<Entry>,
    pub repeat: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Routines {
    pub routines: Vec<Routine>,
    pub first_due: FirstDue,
    pub at_end: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Finish {
    pub when_finished: WhenFinished,
    pub on_change: OnChange,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Code {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub queued: Option<Queued>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub routines: Option<Routines>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub finish: Option<Finish>,
    #[serde(default)]
    pub settings: bool,
    #[serde(default)]
    pub layouts: Layouts,
}

impl Code {
    pub fn of(queue: &Queue, part: Part, settings: bool, layouts: &Layouts) -> Self {
        let shared = |entry: &Entry| Entry {
            settings: if settings {
                entry.settings.clone()
            } else {
                Map::new()
            },
            spec_hash: None,
            ..entry.clone()
        };
        let queued = (part != Part::Routines).then(|| Queued {
            entries: queue.entries.iter().map(shared).collect(),
            repeat: queue.repeat,
        });
        let routines = (part != Part::Queued).then(|| Routines {
            routines: queue
                .routines
                .iter()
                .map(|r| Routine {
                    entry: shared(&r.entry),
                    every_minutes: r.every_minutes,
                })
                .collect(),
            first_due: queue.first_due,
            at_end: queue.routines_at_end,
        });
        let finish = (part == Part::All).then_some(Finish {
            when_finished: queue.when_finished,
            on_change: queue.on_change,
        });
        let mut code = Self {
            queued,
            routines,
            finish,
            settings,
            layouts: Layouts::default(),
        };
        if settings {
            code.layouts = picked_layouts(layouts, code.entries());
        }
        code
    }

    pub fn entries(&self) -> impl Iterator<Item = &Entry> {
        let queued = self.queued.iter().flat_map(|q| &q.entries);
        queued.chain(
            self.routines
                .iter()
                .flat_map(|r| r.routines.iter().map(|r| &r.entry)),
        )
    }

    pub fn entries_mut(&mut self) -> impl Iterator<Item = &mut Entry> {
        let queued = self.queued.iter_mut().flat_map(|q| &mut q.entries);
        let routines = self
            .routines
            .iter_mut()
            .flat_map(|r| r.routines.iter_mut().map(|r| &mut r.entry));
        queued.chain(routines)
    }

    pub fn summary(&self) -> String {
        let count = |n: usize, what: &str| match n {
            1 => format!("1 {what} task"),
            n => format!("{n} {what} tasks"),
        };
        let mut parts = Vec::new();
        if let Some(queued) = &self.queued {
            parts.push(count(queued.entries.len(), "queued"));
        }
        if let Some(routines) = &self.routines {
            parts.push(count(routines.routines.len(), "routine"));
        }
        let mut text = parts.join(" and ");
        if self.settings {
            text.push_str(", with their settings");
        }
        let layouts =
            self.layouts.equipment.len() + self.layouts.inventory.len() + self.layouts.prayer.len();
        match layouts {
            0 => {}
            1 => text.push_str(" and 1 layout"),
            n => text.push_str(&format!(" and {n} layouts")),
        }
        text
    }

    fn problem(&self) -> Option<String> {
        if self.queued.is_none() && self.routines.is_none() {
            return Some("it holds no tasks".into());
        }
        let queued = self.queued.as_ref().map_or(0, |q| q.entries.len());
        let routines = self.routines.as_ref().map_or(0, |r| r.routines.len());
        if queued > MAX_ENTRIES || routines > MAX_ENTRIES {
            return Some(format!("it holds more than {MAX_ENTRIES} tasks of a kind"));
        }
        if let Some(entry) = self.entries().find(|e| {
            e.script_id.is_empty()
                || e.script_id.len() > MAX_TEXT
                || e.title.len() > MAX_TEXT
                || e.goal.as_ref().is_some_and(|g| g.counter.len() > MAX_TEXT)
        }) {
            return Some(format!("a task's script isn't valid ({:.40})", entry.title));
        }
        if let Some(problem) = self.entries().find_map(Entry::limits_problem) {
            return Some(problem);
        }
        if self
            .routines
            .iter()
            .flat_map(|r| &r.routines)
            .any(|r| r.every_minutes == 0 || r.every_minutes > MAX_MINUTES)
        {
            return Some(format!("a routine runs every 1 to {MAX_MINUTES} minutes"));
        }
        let layouts = &self.layouts;
        let names = names(&layouts.equipment)
            .chain(names(&layouts.inventory))
            .chain(names(&layouts.prayer));
        if [
            layouts.equipment.len(),
            layouts.inventory.len(),
            layouts.prayer.len(),
        ]
        .iter()
        .any(|&n| n > MAX_LAYOUTS)
            || names
                .clone()
                .any(|n| n.trim().is_empty() || n.len() > MAX_TEXT)
        {
            return Some("its layouts aren't valid".into());
        }
        None
    }
}

fn names<L: Layout>(layouts: &[L]) -> impl Iterator<Item = &str> + Clone {
    layouts.iter().map(Layout::name)
}

fn picked_layouts<'a>(layouts: &Layouts, entries: impl Iterator<Item = &'a Entry>) -> Layouts {
    let picked: HashSet<&str> = entries
        .flat_map(|e| e.settings.values())
        .filter_map(Value::as_str)
        .collect();
    let keep = |name: &str| picked.contains(name);
    Layouts {
        equipment: layouts
            .equipment
            .iter()
            .filter(|l| keep(&l.name))
            .cloned()
            .collect(),
        inventory: layouts
            .inventory
            .iter()
            .filter(|l| keep(&l.name))
            .cloned()
            .collect(),
        prayer: layouts
            .prayer
            .iter()
            .filter(|l| keep(&l.name))
            .cloned()
            .collect(),
    }
}

pub fn encode(code: &Code) -> Result<String, String> {
    let json = serde_json::to_vec(code).map_err(|e| e.to_string())?;
    let mut deflate = flate2::write::DeflateEncoder::new(Vec::new(), flate2::Compression::best());
    deflate.write_all(&json).map_err(|e| e.to_string())?;
    let packed = deflate.finish().map_err(|e| e.to_string())?;
    Ok(format!("{PREFIX}{}", URL_SAFE_NO_PAD.encode(packed)))
}

pub fn decode(text: &str) -> Result<Code, String> {
    let invalid = |why: &str| format!("That isn't a queue code: {why}.");
    let text = text.trim();
    if text.len() > MAX_CODE {
        return Err(invalid("it's too long"));
    }
    let body = text
        .strip_prefix(PREFIX)
        .ok_or_else(|| invalid(&format!("queue codes start with {PREFIX}")))?;
    let packed = URL_SAFE_NO_PAD
        .decode(body.split_whitespace().collect::<String>())
        .map_err(|_| invalid("it was cut or changed"))?;
    let mut json = Vec::new();
    flate2::read::DeflateDecoder::new(packed.as_slice())
        .take(MAX_JSON + 1)
        .read_to_end(&mut json)
        .map_err(|_| invalid("it was cut or changed"))?;
    if json.len() as u64 > MAX_JSON {
        return Err(invalid("it unpacks too large"));
    }
    let code: Code =
        serde_json::from_slice(&json).map_err(|_| invalid("it was made by another loader"))?;
    if let Some(problem) = code.problem() {
        return Err(invalid(&problem));
    }
    Ok(code)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::layouts::Prayer;
    use crate::queue::Goal;
    use serde_json::json;

    fn entry(title: &str) -> Entry {
        let mut entry = Entry::new(title.to_lowercase(), title.into());
        entry.settings.insert("boss".into(), json!("Giant mole"));
        entry.settings.insert("pray".into(), json!("Boost"));
        entry.spec_hash = Some("hash".into());
        entry.max_minutes = Some(60);
        entry.goal = Some(Goal {
            counter: "kills".into(),
            target: 20.0,
        });
        entry
    }

    fn queue() -> Queue {
        Queue {
            entries: vec![entry("Bosses"), entry("Miner")],
            routines: vec![Routine {
                entry: entry("Birdhouses"),
                every_minutes: 50,
            }],
            repeat: true,
            first_due: FirstDue::AtStart,
            routines_at_end: true,
            when_finished: WhenFinished::StayLoggedIn,
            on_change: OnChange::Skip,
            ..Default::default()
        }
    }

    fn layouts() -> Layouts {
        let prayer = |name: &str| Prayer {
            name: name.into(),
            prayers: vec!["piety".into()],
        };
        Layouts {
            prayer: vec![prayer("Boost"), prayer("Unused")],
            ..Default::default()
        }
    }

    #[test]
    fn each_part_carries_only_its_tasks_and_options() {
        let queue = queue();
        let queued = Code::of(&queue, Part::Queued, false, &layouts());
        assert_eq!(queued.queued.as_ref().unwrap().entries.len(), 2);
        assert!(queued.routines.is_none() && queued.finish.is_none());
        let routines = Code::of(&queue, Part::Routines, false, &layouts());
        let carried = routines.routines.as_ref().unwrap();
        assert_eq!(
            (carried.first_due, carried.at_end),
            (FirstDue::AtStart, true)
        );
        assert!(routines.queued.is_none() && routines.finish.is_none());
        let all = Code::of(&queue, Part::All, false, &layouts());
        assert!(all.queued.is_some() && all.routines.is_some() && all.finish.is_some());
    }

    #[test]
    fn structure_keeps_limits_but_drops_settings_and_layouts() {
        let code = Code::of(&queue(), Part::All, false, &layouts());
        let first = code.entries().next().unwrap();
        assert!(first.settings.is_empty() && first.spec_hash.is_none());
        assert_eq!(first.max_minutes, Some(60));
        assert!(first.goal.is_some());
        assert_eq!(code.layouts, Layouts::default());
    }

    #[test]
    fn settings_bring_only_the_layouts_they_pick() {
        let code = Code::of(&queue(), Part::Queued, true, &layouts());
        assert_eq!(
            code.entries().next().unwrap().settings["boss"],
            "Giant mole"
        );
        let names: Vec<&str> = code
            .layouts
            .prayer
            .iter()
            .map(|l| l.name.as_str())
            .collect();
        assert_eq!(names, ["Boost"]);
    }

    #[test]
    fn a_code_reads_back_as_it_was_written() {
        let code = Code::of(&queue(), Part::All, true, &layouts());
        let text = encode(&code).unwrap();
        assert!(text.starts_with(PREFIX));
        assert_eq!(decode(&format!("  {text}\n")).unwrap(), code);
    }

    #[test]
    fn broken_or_hostile_codes_are_refused() {
        assert!(decode("hello").is_err());
        assert!(decode(&format!("{PREFIX}!!!")).is_err());
        let text = encode(&Code::of(&queue(), Part::All, true, &layouts())).unwrap();
        assert!(decode(&text[..text.len() - 10]).is_err());
        let mut code = Code::of(&queue(), Part::Queued, false, &layouts());
        code.queued.as_mut().unwrap().entries[0].max_minutes = Some(MAX_MINUTES + 1);
        assert!(decode(&encode(&code).unwrap()).is_err());
        let mut code = Code::of(&queue(), Part::Routines, false, &layouts());
        code.routines.as_mut().unwrap().routines[0].every_minutes = 0;
        assert!(decode(&encode(&code).unwrap()).is_err());
        let empty = Code {
            queued: None,
            routines: None,
            finish: None,
            settings: false,
            layouts: Layouts::default(),
        };
        assert!(decode(&encode(&empty).unwrap()).is_err());
        let mut bomb = flate2::write::DeflateEncoder::new(Vec::new(), flate2::Compression::best());
        bomb.write_all(&vec![b' '; (MAX_JSON + 10) as usize])
            .unwrap();
        let bomb = format!("{PREFIX}{}", URL_SAFE_NO_PAD.encode(bomb.finish().unwrap()));
        assert!(decode(&bomb).unwrap_err().contains("too large"));
    }
}
