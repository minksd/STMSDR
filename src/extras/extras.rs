use core::u16;

use crate::{ADC_BUFFER_COUNT, ADC_BUFFER_SIZE};
use embassy_sync::blocking_mutex::NoopMutex as Mutex;

#[derive(Debug)]
pub enum Error {
    ContentBufferOutOfBoundsRead,
}

pub struct SafeContentBuffer {
    buffer_ring: [Mutex<[u16; ADC_BUFFER_SIZE as usize]>; ADC_BUFFER_COUNT as usize],
}

impl SafeContentBuffer {
    pub fn new() -> Self {
        SafeContentBuffer {
            buffer_ring: { core::array::from_fn(|_| Mutex::new([0u16; ADC_BUFFER_SIZE as usize])) },
        }
    }
    pub fn get_from_buffer(
        &self,
        buffer_index: u16,
    ) -> Result<&Mutex<[u16; ADC_BUFFER_SIZE as usize]>, Error> {
        match self.buffer_ring.get(buffer_index as usize) {
            Some(val) => Ok(val),
            None => Err(Error::ContentBufferOutOfBoundsRead),
        }
    }
}
