//! Pings for tests, without a network.

use std::{
    collections::HashMap,
    net::IpAddr,
    sync::{Mutex, PoisonError},
};

use async_trait::async_trait;

use super::{PingError, Pinger};

/// Answers for the addresses it was told about. Others never answer.
#[derive(Debug, Default)]
pub struct MemoryPinger {
    answers: Mutex<HashMap<IpAddr, Vec<Option<f32>>>>,
}

impl MemoryPinger {
    /// Sets what an address answers from now on. The pattern is repeated for as
    /// many pings as are sent.
    pub fn answer(&self, address: IpAddr, pattern: &[Option<f32>]) {
        self.answers
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .insert(address, pattern.to_vec());
    }
}

#[async_trait]
impl Pinger for MemoryPinger {
    async fn ping(&self, address: IpAddr, count: u16) -> Result<Vec<Option<f32>>, PingError> {
        let answers = self.answers.lock().unwrap_or_else(PoisonError::into_inner);
        let pattern = answers.get(&address).map_or(&[None][..], Vec::as_slice);
        Ok(pattern.iter().copied().cycle().take(count.into()).collect())
    }
}
