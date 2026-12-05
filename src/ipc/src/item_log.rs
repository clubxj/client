use crate::{ring, Mapped};
use alloc::{format, string::String};
use core::{
    ptr::{addr_of, addr_of_mut, read_volatile, write_volatile},
    sync::atomic::{AtomicU32, AtomicU64, Ordering},
};

pub fn item_log_memory_name(pid: u32) -> String {
    format!("AGENT_ITEMS_{pid}")
}

pub fn item_wake_event_name(pid: u32, slot: u32) -> String {
    format!("AGENT_ITEMS_WAKE_{pid}_{slot}")
}

const SUBSCRIBER_SLOTS: u32 = 32;

const SLOT_COUNT: usize = 8192;

pub const NO_TICK: i32 = -1;

#[repr(C)]
pub(crate) struct Slot {
    commit: AtomicU64,
    time_ms: u64,
    tick: i32,
    container: i32,
    slot: i32,
    old_item: i32,
    old_quantity: i32,
    new_item: i32,
    new_quantity: i32,
    old_known: u8,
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
}

pub const LOG_SIZE: usize = size_of::<Log>();

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Change {
    pub tick: i32,
    pub container: i32,
    pub slot: i32,
    pub old_known: bool,
    pub old_item: i32,
    pub old_quantity: i32,
    pub new_item: i32,
    pub new_quantity: i32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub sequence: u64,
    pub time_ms: u64,
    pub change: Change,
}

pub type Page = ring::Page<Entry>;

impl<'a> Mapped<'a, Log> {
    pub fn init(self) {
        unsafe { ring::Header::init::<Slot, SLOT_COUNT>(addr_of_mut!((*self.as_ptr()).header)) }
    }

    pub fn is_compatible(self) -> bool {
        unsafe {
            ring::Header::is_compatible::<Slot, SLOT_COUNT>(addr_of!((*self.as_ptr()).header))
        }
    }

    pub fn push(self, time_ms: u64, change: &Change) {
        let log = self.as_ptr();
        unsafe {
            ring::push(&(*log).header, addr_of!((*log).entries), |slot| {
                write_volatile(addr_of_mut!((*slot).time_ms), time_ms);
                write_volatile(addr_of_mut!((*slot).tick), change.tick);
                write_volatile(addr_of_mut!((*slot).container), change.container);
                write_volatile(addr_of_mut!((*slot).slot), change.slot);
                write_volatile(addr_of_mut!((*slot).old_item), change.old_item);
                write_volatile(addr_of_mut!((*slot).old_quantity), change.old_quantity);
                write_volatile(addr_of_mut!((*slot).new_item), change.new_item);
                write_volatile(addr_of_mut!((*slot).new_quantity), change.new_quantity);
                write_volatile(addr_of_mut!((*slot).old_known), change.old_known as u8);
            });
        }
    }

    fn subscriber_bits(self) -> &'a AtomicU32 {
        unsafe { &(*self.as_ptr()).subscribers }
    }

    pub fn subscribers(self) -> u32 {
        self.subscriber_bits().load(Ordering::Acquire)
    }

    pub fn subscribe(self, create_event: impl FnMut(u32) -> bool) -> Option<u32> {
        ring::subscribe(self.subscriber_bits(), SUBSCRIBER_SLOTS, create_event)
    }

    pub fn unsubscribe(self, slot: u32) {
        ring::unsubscribe(self.subscriber_bits(), slot);
    }

    pub fn written(self) -> u64 {
        unsafe { (*self.as_ptr()).header.written() }
    }

    pub fn read_since(self, since: u64, limit: usize) -> Page {
        let log = self.as_ptr();
        unsafe {
            ring::read_since(
                &(*log).header,
                addr_of!((*log).entries),
                since,
                limit,
                |at, slot| Entry {
                    sequence: at,
                    time_ms: read_volatile(addr_of!((*slot).time_ms)),
                    change: Change {
                        tick: read_volatile(addr_of!((*slot).tick)),
                        container: read_volatile(addr_of!((*slot).container)),
                        slot: read_volatile(addr_of!((*slot).slot)),
                        old_known: read_volatile(addr_of!((*slot).old_known)) != 0,
                        old_item: read_volatile(addr_of!((*slot).old_item)),
                        old_quantity: read_volatile(addr_of!((*slot).old_quantity)),
                        new_item: read_volatile(addr_of!((*slot).new_item)),
                        new_quantity: read_volatile(addr_of!((*slot).new_quantity)),
                    },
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

    fn change(slot: i32, new_item: i32) -> Change {
        Change {
            tick: 100,
            container: 93,
            slot,
            old_known: true,
            old_item: -1,
            old_quantity: 0,
            new_item,
            new_quantity: 1,
        }
    }

    #[test]
    fn layout() {
        assert_eq!(size_of::<Slot>(), 48);
        assert_eq!(core::mem::offset_of!(Log, entries), 64);
        assert_eq!(LOG_SIZE, 64 + SLOT_COUNT * 48);
    }

    #[test]
    fn reads_what_was_pushed_in_order() {
        let memory = memory();
        let log = memory.mapped();
        assert!(log.is_compatible());
        log.push(10, &change(0, 995));
        log.push(
            11,
            &Change {
                old_known: false,
                ..change(1, 1511)
            },
        );
        let page = log.read_since(0, 10);
        assert_eq!((page.next, page.dropped), (2, 0));
        assert_eq!(
            page.entries[0],
            Entry {
                sequence: 0,
                time_ms: 10,
                change: change(0, 995)
            }
        );
        assert!(!page.entries[1].change.old_known);
        assert_eq!(log.written(), 2);

        log.push(12, &change(2, 590));
        let page = log.read_since(page.next, 10);
        assert_eq!(
            (page.entries.len(), page.entries[0].sequence, page.next),
            (1, 2, 3)
        );
    }
}
