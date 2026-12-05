use crate::{ring, Mapped};
use alloc::{format, string::String, vec::Vec};
use core::{
    ptr::{addr_of, addr_of_mut, read_volatile, write_volatile},
    sync::atomic::{AtomicI32, AtomicU32, AtomicU64, Ordering},
};

pub fn script_runs_memory_name(pid: u32) -> String {
    format!("AGENT_SCRIPTS_{pid}")
}

pub fn script_wake_event_name(pid: u32, slot: u32) -> String {
    format!("AGENT_SCRIPTS_WAKE_{pid}_{slot}")
}

pub const SLOT_COUNT: usize = 32768;

pub const ARG_COUNT: usize = 16;

const SUBSCRIBER_SLOTS: u32 = 32;

pub const FILTER_IDS: usize = 16;

pub type Filter = [i32; FILTER_IDS];

const NO_ID: i32 = -1;

pub mod phase {
    pub const START: u8 = 0;
    pub const END: u8 = 1;
}

pub mod arg_kind {
    pub const INT: u8 = 1;
    pub const STRING: u8 = 2;
    pub const OTHER: u8 = 0;
}

#[repr(C)]
pub(crate) struct Slot {
    commit: AtomicU64,
    time_us: u64,
    event_type: i32,
    tick: i32,
    arg_count: u16,
    depth: u8,
    stored: u8,
    phase: u8,
    kinds: [u8; ARG_COUNT],
    values: [i32; ARG_COUNT],
}

impl ring::Slot for Slot {
    unsafe fn commit<'a>(slot: *const Self) -> &'a AtomicU64 {
        &*addr_of!((*slot).commit)
    }
}

#[repr(C)]
pub struct Log {
    header: ring::Header,
    subscribers: AtomicU32,
    reserved: [u8; 44],
    entries: [Slot; SLOT_COUNT],
    filters: [[AtomicI32; FILTER_IDS]; SUBSCRIBER_SLOTS as usize],
}

pub const LOG_SIZE: usize = size_of::<Log>();

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub sequence: u64,
    pub time_us: u64,
    pub event_type: i32,
    pub tick: Option<i32>,
    pub phase: u8,
    pub arg_count: u16,
    pub depth: u8,
    pub args: Vec<(u8, i32)>,
}

pub(crate) type Page = ring::Page<Entry>;

pub fn filter(ids: &[i32]) -> Option<Filter> {
    if ids.len() > FILTER_IDS || ids.iter().any(|&id| id < 0) {
        return None;
    }
    let mut filter = [NO_ID; FILTER_IDS];
    filter[..ids.len()].copy_from_slice(ids);
    Some(filter)
}

pub fn filter_has(filter: &Filter, id: i32) -> bool {
    id >= 0 && filter.contains(&id)
}

pub struct Run<'a> {
    pub phase: u8,
    pub event_type: i32,
    pub tick: Option<i32>,
    pub depth: u8,
    pub arg_count: u16,
    pub args: &'a [(u8, i32)],
}

impl<'a> Mapped<'a, Log> {
    pub fn init(self) {
        unsafe { ring::Header::init::<Slot, SLOT_COUNT>(addr_of_mut!((*self.as_ptr()).header)) }
    }

    pub fn is_compatible(self) -> bool {
        unsafe {
            ring::Header::is_compatible::<Slot, SLOT_COUNT>(addr_of!((*self.as_ptr()).header))
        }
    }

    fn subscriber_bits(self) -> &'a AtomicU32 {
        unsafe { &(*self.as_ptr()).subscribers }
    }

    fn filter_words(self, slot: usize) -> &'a [AtomicI32; FILTER_IDS] {
        unsafe { &(*self.as_ptr()).filters[slot] }
    }

    pub fn subscribers_for(self, id: i32) -> u32 {
        if id < 0 {
            return 0;
        }
        ring::subscribers_where(self.subscriber_bits(), |slot| {
            self.filter_words(slot)
                .iter()
                .any(|wanted| wanted.load(Ordering::Acquire) == id)
        })
    }

    pub fn subscribe(self, mut create_event: impl FnMut(u32) -> bool) -> Option<u32> {
        ring::subscribe(self.subscriber_bits(), SUBSCRIBER_SLOTS, |slot| {
            let created = create_event(slot);
            if created {
                self.set_filter(slot, &[NO_ID; FILTER_IDS]);
            }
            created
        })
    }

    pub fn set_filter(self, slot: u32, filter: &Filter) {
        for (word, &id) in self.filter_words(slot as usize).iter().zip(filter) {
            word.store(id, Ordering::Release);
        }
    }

    pub fn unsubscribe(self, slot: u32) {
        ring::unsubscribe(self.subscriber_bits(), slot);
    }

    pub fn written(self) -> u64 {
        unsafe { (*self.as_ptr()).header.written() }
    }

    pub fn push(self, time_us: u64, run: &Run) {
        let Run {
            phase,
            event_type,
            tick,
            depth,
            arg_count,
            args,
        } = *run;
        let stored = args.len().min(ARG_COUNT);
        let log = self.as_ptr();
        unsafe {
            ring::push(&(*log).header, addr_of!((*log).entries), |slot| {
                write_volatile(addr_of_mut!((*slot).time_us), time_us);
                write_volatile(addr_of_mut!((*slot).event_type), event_type);
                write_volatile(addr_of_mut!((*slot).tick), tick.unwrap_or(-1));
                write_volatile(addr_of_mut!((*slot).phase), phase);
                write_volatile(addr_of_mut!((*slot).arg_count), arg_count);
                write_volatile(addr_of_mut!((*slot).depth), depth);
                write_volatile(addr_of_mut!((*slot).stored), stored as u8);
                for (i, &(kind, value)) in args[..stored].iter().enumerate() {
                    write_volatile(addr_of_mut!((*slot).kinds[i]), kind);
                    write_volatile(addr_of_mut!((*slot).values[i]), value);
                }
            });
        }
    }

    pub fn read_since(self, since: u64, limit: usize) -> Page {
        let log = self.as_ptr();
        unsafe {
            ring::read_since(
                &(*log).header,
                addr_of!((*log).entries),
                since,
                limit,
                |at, slot| {
                    let stored = (read_volatile(addr_of!((*slot).stored)) as usize).min(ARG_COUNT);
                    let args = (0..stored)
                        .map(|i| {
                            (
                                read_volatile(addr_of!((*slot).kinds[i])),
                                read_volatile(addr_of!((*slot).values[i])),
                            )
                        })
                        .collect();
                    Entry {
                        sequence: at,
                        time_us: read_volatile(addr_of!((*slot).time_us)),
                        event_type: read_volatile(addr_of!((*slot).event_type)),
                        tick: Some(read_volatile(addr_of!((*slot).tick))).filter(|&tick| tick >= 0),
                        phase: read_volatile(addr_of!((*slot).phase)),
                        arg_count: read_volatile(addr_of!((*slot).arg_count)),
                        depth: read_volatile(addr_of!((*slot).depth)),
                        args,
                    }
                },
            )
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ring::Zeroed;

    fn memory() -> Zeroed<Log> {
        Zeroed::<Log>::init(|log| log.init())
    }

    fn run<'a>(
        phase: u8,
        event_type: i32,
        depth: u8,
        arg_count: u16,
        args: &'a [(u8, i32)],
    ) -> Run<'a> {
        Run {
            phase,
            event_type,
            tick: Some(100),
            depth,
            arg_count,
            args,
        }
    }

    #[test]
    fn layout() {
        assert_eq!(size_of::<Slot>(), 112);
        assert_eq!(core::mem::offset_of!(Log, entries), 64);
        assert_eq!(
            LOG_SIZE,
            64 + SLOT_COUNT * 112 + SUBSCRIBER_SLOTS as usize * FILTER_IDS * 4
        );
    }

    #[test]
    fn reads_what_was_pushed_in_order() {
        let memory = memory();
        let log = memory.mapped();
        assert!(log.is_compatible());
        log.push(
            10,
            &run(
                phase::START,
                76,
                0,
                3,
                &[
                    (arg_kind::INT, 6697),
                    (arg_kind::STRING, 0),
                    (arg_kind::INT, -1),
                ],
            ),
        );
        log.push(25, &run(phase::END, 76, 0, 3, &[(arg_kind::INT, 6697)]));
        let page = log.read_since(0, 10);
        assert_eq!((page.next, page.dropped), (2, 0));
        assert_eq!(
            page.entries[0],
            Entry {
                sequence: 0,
                time_us: 10,
                event_type: 76,
                tick: Some(100),
                phase: phase::START,
                arg_count: 3,
                depth: 0,
                args: alloc::vec![(1, 6697), (2, 0), (1, -1)]
            }
        );
        assert_eq!(
            (
                page.entries[1].phase,
                page.entries[1].time_us,
                page.entries[1].args.len()
            ),
            (phase::END, 25, 1)
        );

        log.push(
            30,
            &Run {
                tick: None,
                ..run(phase::START, 12, 1, 1, &[(arg_kind::INT, 5)])
            },
        );
        let page = log.read_since(page.next, 10);
        assert_eq!(
            (
                page.entries.len(),
                page.entries[0].sequence,
                page.entries[0].tick,
                page.entries[0].depth,
                page.next
            ),
            (1, 2, None, 1, 3)
        );
    }

    #[test]
    fn keeps_only_the_first_arguments_but_the_whole_count() {
        let memory = memory();
        let log = memory.mapped();
        let args: Vec<(u8, i32)> = (0..20).map(|i| (arg_kind::INT, i)).collect();
        log.push(0, &run(phase::START, 76, 0, 20, &args));
        let entry = &log.read_since(0, 1).entries[0];
        assert_eq!(entry.arg_count, 20);
        assert_eq!(entry.args, args[..ARG_COUNT]);
    }

    #[test]
    fn subscribers_are_woken_only_for_their_script_ids() {
        let memory = memory();
        let log = memory.mapped();
        assert_eq!(log.subscribers_for(5980), 0);
        let first = log.subscribe(|_| true).unwrap();
        let second = log.subscribe(|_| true).unwrap();
        assert_eq!(log.subscribers_for(5980), 0);
        log.set_filter(first, &filter(&[5980, 6697]).unwrap());
        log.set_filter(second, &filter(&[6697]).unwrap());
        assert_eq!(log.subscribers_for(5980), 1 << first);
        assert_eq!(log.subscribers_for(6697), (1 << first) | (1 << second));
        assert_eq!(log.subscribers_for(-1), 0);
        log.unsubscribe(first);
        assert_eq!(log.subscribers_for(5980), 0);
        assert!(filter(&[-3]).is_none());
        assert!(filter(&[1; FILTER_IDS + 1]).is_none());
        assert!(filter_has(&filter(&[7]).unwrap(), 7));
        assert!(!filter_has(&filter(&[]).unwrap(), -1));
    }
}
