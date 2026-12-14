use std::{
    sync::{
        atomic::{AtomicU32, Ordering},
        Mutex, OnceLock,
    },
    time::Instant,
};

use decode::menu::{Controls, Entry, Geometry, MenuObject, Opened, Rect, Submenu, MAX_ENTRIES};
use ipc::{read::Memory, state::MenuEntryInfo};

use super::{
    detour::function,
    offsets::{MenuEditor, MenuLayout},
    own::{on_other_thread, OwnMemory, LAYOUT},
};

const ROW_SIZE: u64 = 24;
const ROW_INDEX: u64 = 8;
const SUBMENUS: usize = 4;
const SUBMENU_ENTRIES: u64 = 64;
const VIEW_SPAN: u64 = 0x1000;
const PATH_LIMIT: u64 = 8;

static LIST_ENTRIES: AtomicU32 = AtomicU32::new(u32::MAX);
static CAPTURED: Mutex<Option<(Instant, decode::menu::Menu)>> = Mutex::new(None);
static LAYOUT_RULE: OnceLock<MenuLayout> = OnceLock::new();
static EDITOR_RULE: OnceLock<MenuEditor> = OnceLock::new();

pub fn set_menu_layout(rule: MenuLayout) {
    let _ = LAYOUT_RULE.set(rule);
}

pub fn set_menu_editor(rule: MenuEditor) {
    let _ = EDITOR_RULE.set(rule);
}

fn current(memory: &OwnMemory) -> Option<MenuObject> {
    MenuObject::current(memory, LAYOUT.get()?)
}

#[repr(C)]
#[derive(Default, Clone, Copy)]
struct LayoutOut {
    menu: [i32; 4],
    header: [i32; 4],
    rows: [i32; 4],
    header_height: i32,
    row_height: i32,
    rows_total: i32,
    scroll: i32,
    rest: [i32; 8],
    icon_inset: i32,
    tail: i32,
}

const _: () = assert!(std::mem::size_of::<LayoutOut>() == 0x68);

impl LayoutOut {
    fn geometry(&self, margin: i32) -> Geometry {
        let [x, y, width, height] = self.menu;
        let [rows_x, rows_y, rows_width, rows_height] = self.rows;
        Geometry {
            x,
            y,
            width,
            height,
            rows_x,
            rows_y,
            rows_width,
            rows_height,
            header_height: self.header_height,
            row_height: self.row_height,
            scroll: self.scroll,
            margin,
        }
    }

    fn edit_button(&self) -> Rect {
        let [x, y, width, height] = self.header;
        let side = (height - 2 * self.icon_inset).max(0);
        Rect {
            x: x + width - self.icon_inset - side,
            y: y + self.icon_inset,
            width: side,
            height: side,
        }
    }
}

#[derive(Clone, Copy)]
struct Lists {
    menu: MenuObject,
    owner: u64,
    editor: Option<&'static MenuEditor>,
}

impl Lists {
    fn view(&self, layout: &MenuLayout) -> u64 {
        self.owner + layout.view as u64
    }
}

fn read_layout(lists: Lists, path: &[u64]) -> Option<LayoutOut> {
    let layout = LAYOUT_RULE.get()?;
    let function: unsafe extern "C" fn(u64, *mut LayoutOut, *const [u64; 3]) -> *mut LayoutOut =
        unsafe { function(lists.menu.module_base + layout.function as u64) };
    let empty = 0u64;
    let begin = if path.is_empty() {
        &empty as *const u64 as u64
    } else {
        path.as_ptr() as u64
    };
    let end = begin + 8 * path.len() as u64;
    let vector = [begin, end, end];
    let mut out = LayoutOut::default();
    unsafe { function(lists.view(layout), &mut out, &vector) };
    Some(out)
}

fn vector(memory: &impl Memory, at: u64, size: u64, max: u64) -> Option<(u64, u64)> {
    let (begin, end) = (memory.u64(at)?, memory.u64(at + 8)?);
    (end >= begin && (end - begin) % size == 0 && (end - begin) / size <= max)
        .then_some((begin, (end - begin) / size))
}

struct Row {
    info: MenuEntryInfo,
    entry: u64,
    kind: i32,
}

fn list_entries(memory: &impl Memory, menu: MenuObject, list: u64) -> Option<u64> {
    let known = LIST_ENTRIES.load(Ordering::Relaxed);
    if known != u32::MAX {
        return Some(known as u64);
    }
    let vector = menu.entries_offset(memory)?;
    let offset = list.checked_sub(menu.object).filter(|&o| o <= vector)?;
    LIST_ENTRIES.store((vector - offset) as u32, Ordering::Relaxed);
    Some(vector - offset)
}

fn editor_entry(memory: &impl Memory, editor: &MenuEditor, entry: u64) -> MenuEntryInfo {
    let mut info = MenuEntryInfo::default();
    decode::menu::string(memory, entry + editor.option as u64, &mut info.option);
    decode::menu::string(memory, entry + editor.target as u64, &mut info.target);
    info
}

fn read_rows(memory: &impl Memory, lists: Lists, rows: u64, max: u64) -> Option<Vec<Row>> {
    let layout = LAYOUT_RULE.get()?;
    let (begin, count) = vector(memory, rows, ROW_SIZE, max)?;
    (0..count)
        .map(|k| {
            let row = begin + k * ROW_SIZE;
            let list = memory.u64(row)?;
            let index = memory.u64(row + ROW_INDEX)?;
            let (entries, size) = match lists.editor {
                Some(editor) => (editor.entries as u64, editor.entry_size as u64),
                None => (
                    list_entries(memory, lists.menu, list)?,
                    lists.menu.rules.entry_size as u64,
                ),
            };
            let (first, n) = vector(memory, list + entries, size, MAX_ENTRIES)?;
            if index >= n {
                return None;
            }
            let entry = first + index * size;
            let (mut info, kind) = match lists.editor {
                Some(editor) => (
                    editor_entry(memory, editor, entry),
                    memory.i32(entry + editor.kind as u64)?,
                ),
                None => (lists.menu.entry(memory, entry)?, 0),
            };
            info.submenu = (memory.u64(row + layout.submenu as u64)? != 0) as u8;
            Some(Row { info, entry, kind })
        })
        .collect()
}

fn open_path(memory: &impl Memory, owner: u64) -> Option<Vec<u64>> {
    let layout = LAYOUT_RULE.get()?;
    let (begin, count) = vector(memory, owner + layout.path as u64, 8, SUBMENUS as u64)?;
    let mut path = (0..count)
        .map(|k| memory.u64(begin + 8 * k))
        .collect::<Option<Vec<_>>>()?;
    let open = memory.u64(owner + layout.open_row as u64)?;
    if open != u64::MAX {
        path.push(open);
    }
    path.truncate(SUBMENUS);
    Some(path)
}

fn entries(rows: &[Row]) -> Vec<Entry> {
    rows.iter().map(|row| Entry::from(&row.info)).collect()
}

fn entry_path(memory: &impl Memory, editor: &MenuEditor, entry: u64) -> Option<Vec<u64>> {
    let (begin, count) = vector(memory, entry + editor.path as u64, 8, PATH_LIMIT)?;
    (0..count).map(|k| memory.u64(begin + 8 * k)).collect()
}

fn control_boxes(
    lists: Lists,
    editor: &MenuEditor,
    out: &LayoutOut,
    row: u64,
    arrows: bool,
) -> Option<[Rect; 3]> {
    let layout = LAYOUT_RULE.get()?;
    let function: unsafe extern "C" fn(u64, *mut [Rect; 3], *const LayoutOut, u64, u8) -> u64 =
        unsafe { function(lists.menu.module_base + editor.controls as u64) };
    let mut boxes = [Rect::default(); 3];
    unsafe { function(lists.view(layout), &mut boxes, out, row, arrows as u8) };
    Some(boxes)
}

fn read_controls(
    memory: &impl Memory,
    lists: Lists,
    rows: &[Row],
    path: &[u64],
    out: &LayoutOut,
) -> Vec<Controls> {
    let Some(editor) = lists.editor else {
        return Vec::new();
    };
    let arrows = rows.iter().any(|row| row.info.submenu != 0);
    let count = rows.len();
    rows.iter()
        .enumerate()
        .map(|(n, row)| {
            let mut controls = Controls {
                edit_kind: row.kind,
                ..Controls::default()
            };
            if n + 1 >= count {
                return controls;
            }
            let Some([top, down, right]) = control_boxes(lists, editor, out, n as u64, arrows)
            else {
                return controls;
            };
            controls.move_first = (n > 0).then_some(top);
            controls.move_down = (n + 2 < count).then_some(down);
            if row.kind >= 0 && row.kind != editor.walk_kind {
                let promoted = path.len() >= 2
                    || entry_path(memory, editor, row.entry).as_deref() != Some(path);
                if promoted {
                    controls.toggle_promoted = Some(right);
                } else {
                    controls.toggle_hidden = Some(right);
                }
            }
            controls
        })
        .collect()
}

fn read_submenus(memory: &OwnMemory, lists: Lists) -> Vec<Submenu> {
    let Some(layout) = LAYOUT_RULE.get() else {
        return Vec::new();
    };
    let path = open_path(memory, lists.owner).unwrap_or_default();
    let mut rows = lists.owner + layout.rows as u64;
    let mut submenus = Vec::new();
    for (depth, &row) in path.iter().enumerate() {
        let Some((begin, count)) = vector(memory, rows, ROW_SIZE, MAX_ENTRIES) else {
            break;
        };
        let Some(sub) = (row < count)
            .then(|| memory.u64(begin + row * ROW_SIZE + layout.submenu as u64))
            .flatten()
            .filter(|&s| s != 0)
        else {
            break;
        };
        let prefix = &path[..=depth];
        let (Some(entries), Some(out)) = (
            read_rows(memory, lists, sub, SUBMENU_ENTRIES),
            read_layout(lists, prefix),
        ) else {
            break;
        };
        submenus.push(Submenu {
            row: row as u32,
            controls: read_controls(memory, lists, &entries, prefix, &out),
            entries: self::entries(&entries),
            geometry: out.geometry(layout.margin),
        });
        rows = sub;
    }
    submenus
}

fn alt(memory: &impl Memory, lists: Lists, layout: &MenuLayout) -> Option<bool> {
    let editor = EDITOR_RULE.get()?;
    let style = memory.u64(lists.view(layout) + editor.style as u64)?;
    let mut flag = [0u8];
    memory
        .read(style + editor.alt as u64, &mut flag)
        .then_some(flag[0] != 0)
}

fn editor_of(memory: &impl Memory, menu: MenuObject, minimenu: u64) -> Option<u64> {
    let active = memory.u64(menu.object + menu.rules.open as u64)?;
    (active != minimenu && active > menu.object && active - menu.object < VIEW_SPAN)
        .then_some(active)
}

fn opened(memory: &OwnMemory) -> Option<Opened> {
    let menu = current(memory)?;
    let state = LAYOUT.get()?;
    let Some((layout, minimenu)) = LAYOUT_RULE.get().zip(menu.minimenu(memory)) else {
        return Some(Opened {
            entries: menu
                .sorted_entries(memory, state)?
                .iter()
                .map(Entry::from)
                .collect(),
            geometry: None,
            submenus: Vec::new(),
            edit_button: None,
            alt: None,
            editing: false,
        });
    };
    let editing = editor_of(memory, menu, minimenu);
    let editor = editing.and_then(|_| EDITOR_RULE.get());
    if editing.is_some() && editor.is_none() {
        return Some(Opened {
            entries: Vec::new(),
            geometry: None,
            submenus: Vec::new(),
            edit_button: None,
            alt: None,
            editing: true,
        });
    }
    let lists = Lists {
        menu,
        owner: editing.unwrap_or(minimenu),
        editor,
    };
    let entries = match read_rows(memory, lists, lists.owner + layout.rows as u64, MAX_ENTRIES) {
        Some(rows) => self::entries(&rows),
        None if editor.is_none() => menu
            .sorted_entries(memory, state)?
            .iter()
            .map(Entry::from)
            .collect(),
        None => Vec::new(),
    };
    let out = read_layout(lists, &[]);
    Some(Opened {
        entries,
        geometry: out.map(|out| out.geometry(layout.margin)),
        submenus: out
            .map(|_| read_submenus(memory, lists))
            .unwrap_or_default(),
        edit_button: out.map(|out| out.edit_button()),
        alt: alt(memory, lists, layout),
        editing: editing.is_some(),
    })
}

pub fn capture() {
    if on_other_thread() {
        return;
    }
    let Some(layout) = LAYOUT.get() else { return };
    let memory = OwnMemory;
    let mut menu = decode::menu::menu(&memory, layout);
    if menu.open == Some(true) {
        menu.opened = opened(&memory);
    }
    if let Ok(mut captured) = CAPTURED.lock() {
        *captured = Some((Instant::now(), menu));
    }
}

pub fn captured() -> Option<decode::menu::Menu> {
    let captured = CAPTURED.lock().ok()?;
    let (at, menu) = captured.as_ref()?;
    (at.elapsed() <= super::drawn::MAX_AGE).then(|| menu.clone())
}

pub enum Snapshot {
    Closed(Vec<MenuEntryInfo>),
    Open,
}

pub fn snapshot() -> Option<Snapshot> {
    if on_other_thread() {
        return None;
    }
    let memory = OwnMemory;
    let menu = current(&memory)?;
    let layout = LAYOUT.get()?;
    if menu.open(&memory, layout) == Some(true) {
        return Some(Snapshot::Open);
    }
    menu.sorted_entries(&memory, layout).map(Snapshot::Closed)
}
