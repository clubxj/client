use alloc::{format, string::String, vec::Vec};
use core::ptr::{addr_of, addr_of_mut, copy_nonoverlapping, read_volatile, write_volatile};

use crate::{
    state::{copy_bytes, seqlock_read_with, seqlock_write_with},
    Mapped, PROTOCOL_VERSION,
};

pub fn mapping_name(pid: u32) -> String {
    format!("AGENT_WORLD_{pid}_{PROTOCOL_VERSION}")
}

pub const VIEW: usize = 0;
pub const SCRIPT: usize = 1;
pub const CHANNELS: usize = 2;
const CHANNEL_BYTES: usize = 1 << 20;
const FONT_BYTES: usize = 1 << 17;
const READ_ATTEMPTS: usize = 4;

#[repr(C)]
pub struct Block<const N: usize> {
    sequence: u32,
    writer: u32,
    len: u32,
    data: [u8; N],
}

pub type Channel = Block<CHANNEL_BYTES>;
pub type Font = Block<FONT_BYTES>;

#[repr(C)]
pub struct World {
    font: Font,
    channels: [Channel; CHANNELS],
}

pub const SIZE: usize = size_of::<World>();

impl<'a> Mapped<'a, World> {
    pub fn font(self) -> Mapped<'a, Font> {
        unsafe { self.part(addr_of_mut!((*self.as_ptr()).font)) }
    }

    pub fn channel(self, channel: usize) -> Option<Mapped<'a, Channel>> {
        (channel < CHANNELS)
            .then(|| unsafe { self.part(addr_of_mut!((*self.as_ptr()).channels[channel])) })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Fetch {
    Same,
    Busy,
    Changed {
        sequence: u32,
        writer: u32,
        bytes: Vec<u8>,
    },
}

impl<const N: usize> Mapped<'_, Block<N>> {
    pub fn publish(self, writer: u32, bytes: &[u8]) -> Result<(), String> {
        if bytes.len() > N {
            return Err(format!(
                "{} bytes of world shapes don't fit in {N}",
                bytes.len()
            ));
        }
        let this = self.as_ptr();
        unsafe {
            seqlock_write_with(addr_of_mut!((*this).sequence), this, |this| {
                copy_nonoverlapping(
                    bytes.as_ptr(),
                    addr_of_mut!((*this).data).cast::<u8>(),
                    bytes.len(),
                );
                write_volatile(addr_of_mut!((*this).len), bytes.len() as u32);
                write_volatile(addr_of_mut!((*this).writer), writer);
            });
        }
        Ok(())
    }

    pub fn sequence(self) -> u32 {
        unsafe { read_volatile(addr_of!((*self.as_ptr()).sequence)) }
    }

    pub fn fetch(self, seen: Option<u32>) -> Fetch {
        let sequence = self.sequence();
        if sequence.is_multiple_of(2) && Some(sequence) == seen {
            return Fetch::Same;
        }
        let this = self.as_ptr();
        let read = unsafe {
            seqlock_read_with(addr_of!((*this).sequence), READ_ATTEMPTS, || {
                let len = (read_volatile(addr_of!((*this).len)) as usize).min(N);
                let mut bytes = Vec::new();
                copy_bytes(addr_of!((*this).data).cast(), len, &mut bytes);
                (read_volatile(addr_of!((*this).writer)), bytes)
            })
        };
        match read {
            Some((sequence, _)) if Some(sequence) == seen => Fetch::Same,
            Some((sequence, (writer, bytes))) => Fetch::Changed {
                sequence,
                writer,
                bytes,
            },
            None => Fetch::Busy,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ring::Zeroed;
    use alloc::vec;

    #[test]
    fn a_published_channel_reads_back_once() {
        let memory = Zeroed::<World>::new();
        let channel = memory.mapped().channel(SCRIPT).unwrap();
        assert!(
            matches!(channel.fetch(None), Fetch::Changed { ref bytes, .. } if bytes.is_empty())
        );
        channel.publish(42, &[1, 2, 3]).unwrap();
        let Fetch::Changed {
            sequence,
            writer,
            bytes,
        } = channel.fetch(None)
        else {
            panic!("expected a change");
        };
        assert_eq!((writer, bytes), (42, vec![1, 2, 3]));
        assert_eq!(channel.fetch(Some(sequence)), Fetch::Same);
    }

    #[test]
    fn too_many_bytes_are_refused_and_leave_the_channel_alone() {
        let memory = Zeroed::<World>::new();
        let world = memory.mapped();
        let font = world.font();
        font.publish(1, &[9]).unwrap();
        let before = font.sequence();
        assert!(font.publish(1, &vec![0; FONT_BYTES + 1]).is_err());
        assert_eq!(font.sequence(), before);
        assert!(world.channel(CHANNELS).is_none());
    }

    #[test]
    fn the_mapping_name_carries_the_protocol() {
        assert_eq!(mapping_name(7), format!("AGENT_WORLD_7_{PROTOCOL_VERSION}"));
    }
}
