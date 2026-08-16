//! Event-log storage backends. `InMemoryStore` is always available; the
//! `SledStore` embedded persistent backend is enabled by the `persistent`
//! feature (satisfying the "embedded persistent store, not memory-only"
//! requirement).

use crate::event::{Event, EventId};

#[cfg(feature = "persistent")]
use crate::codec;

use alloc::boxed::Box;
use alloc::vec::Vec;

/// Errors raised by event-store operations.
#[derive(Debug)]
pub enum StoreError {
    #[cfg(feature = "std")]
    Io(std::io::Error),
    Decode,
    Backend(&'static str),
}

impl core::fmt::Display for StoreError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            #[cfg(feature = "std")]
            StoreError::Io(e) => write!(f, "io error: {e}"),
            StoreError::Decode => write!(f, "event decode failure"),
            StoreError::Backend(s) => write!(f, "backend error: {s}"),
        }
    }
}

#[cfg(feature = "std")]
impl std::error::Error for StoreError {}

/// A durable, append-only event log.
pub trait EventStore {
    /// Append an event and return its assigned id.
    fn append(&mut self, event: &Event) -> Result<EventId, StoreError>;
    /// Number of events persisted.
    fn len(&self) -> u64;
    fn is_empty(&self) -> bool {
        self.len() == 0
    }
    /// Iterate events in append order (id, event).
    fn iter(&self) -> Box<dyn Iterator<Item = (EventId, Event)> + '_>;
    /// Drop all persisted events.
    fn clear(&mut self) -> Result<(), StoreError>;
}

/// A non-persistent in-memory event log (used for tests and ephemeral runs).
pub struct InMemoryStore {
    log: Vec<Event>,
}

impl InMemoryStore {
    pub fn new() -> Self {
        InMemoryStore { log: Vec::new() }
    }
}

impl Default for InMemoryStore {
    fn default() -> Self {
        Self::new()
    }
}

impl EventStore for InMemoryStore {
    fn append(&mut self, event: &Event) -> Result<EventId, StoreError> {
        let id = self.log.len() as u64;
        self.log.push(*event);
        Ok(id)
    }
    fn len(&self) -> u64 {
        self.log.len() as u64
    }
    fn iter(&self) -> Box<dyn Iterator<Item = (EventId, Event)> + '_> {
        Box::new(self.log.iter().enumerate().map(|(i, e)| (i as u64, *e)))
    }
    fn clear(&mut self) -> Result<(), StoreError> {
        self.log.clear();
        Ok(())
    }
}

#[cfg(feature = "persistent")]
mod sled_store {
    use super::*;

    const COUNTER_KEY: &[u8] = b"__event_counter__";

    /// Embedded persistent event log backed by `sled`.
    pub struct SledStore {
        db: sled::Db,
        tree: sled::Tree,
    }

    impl SledStore {
        /// Open (or create) a persistent store at the given path.
        pub fn open(path: &str) -> Result<Self, StoreError> {
            let db = sled::open(path).map_err(|e| {
                StoreError::Backend(Box::leak(format!("sled open failed: {e}").into_boxed_str()))
            })?;
            let tree = db.open_tree("event_log").map_err(|e| {
                StoreError::Backend(Box::leak(format!("open_tree failed: {e}").into_boxed_str()))
            })?;
            Ok(SledStore { db, tree })
        }

        fn next_id(&self) -> Result<u64, StoreError> {
            let cur = self.db.get(COUNTER_KEY).map_err(|e| {
                StoreError::Backend(Box::leak(format!("get counter: {e}").into_boxed_str()))
            })?;
            let id = match cur {
                Some(bytes) => {
                    let arr: [u8; 8] = bytes.as_ref().try_into().unwrap_or([0; 8]);
                    u64::from_be_bytes(arr)
                }
                None => 0,
            };
            Ok(id)
        }

        fn bump_counter(&self, id: u64) -> Result<(), StoreError> {
            self.db
                .insert(COUNTER_KEY, &(id + 1).to_be_bytes())
                .map_err(|e| {
                    StoreError::Backend(Box::leak(format!("inc counter: {e}").into_boxed_str()))
                })?;
            self.db.flush().map_err(|e| {
                StoreError::Backend(Box::leak(format!("flush: {e}").into_boxed_str()))
            })?;
            Ok(())
        }
    }

    impl EventStore for SledStore {
        fn append(&mut self, event: &Event) -> Result<EventId, StoreError> {
            let id = self.next_id()?;
            let bytes = codec::encode(event);
            self.tree.insert(id.to_be_bytes(), bytes).map_err(|e| {
                StoreError::Backend(Box::leak(format!("insert: {e}").into_boxed_str()))
            })?;
            self.tree.flush().map_err(|e| {
                StoreError::Backend(Box::leak(format!("flush tree: {e}").into_boxed_str()))
            })?;
            self.bump_counter(id)?;
            Ok(id)
        }
        fn len(&self) -> u64 {
            self.next_id().unwrap_or(0)
        }
        fn iter(&self) -> Box<dyn Iterator<Item = (EventId, Event)> + '_> {
            let mut out = Vec::new();
            for res in self.tree.iter() {
                let Ok((k, v)) = res else { continue };
                let arr: [u8; 8] = k.as_ref().try_into().unwrap_or([0; 8]);
                let id = u64::from_be_bytes(arr);
                if let Some(ev) = codec::decode(&v) {
                    out.push((id, ev));
                }
            }
            Box::new(out.into_iter())
        }
        fn clear(&mut self) -> Result<(), StoreError> {
            self.tree.clear().map_err(|e| {
                StoreError::Backend(Box::leak(format!("clear: {e}").into_boxed_str()))
            })?;
            self.db.remove(COUNTER_KEY).map_err(|e| {
                StoreError::Backend(Box::leak(format!("remove counter: {e}").into_boxed_str()))
            })?;
            self.db.flush().map_err(|e| {
                StoreError::Backend(Box::leak(format!("flush: {e}").into_boxed_str()))
            })?;
            Ok(())
        }
    }
}

#[cfg(feature = "persistent")]
pub use sled_store::SledStore;

#[cfg(all(test, feature = "persistent"))]
mod sled_tests {
    use super::*;
    use crate::event::Event;
    use crate::graph::Hypergraph;
    use tpt_aletheia_core::{Element, PropertyKey};

    fn temp_path(tag: &str) -> std::path::PathBuf {
        let mut p = std::env::temp_dir();
        p.push(format!(
            "aletheia_test_{}_{}_{}",
            tag,
            std::process::id(),
            tag.len()
        ));
        p
    }

    #[test]
    fn sled_persists_and_replays_events() {
        let path = temp_path("replay");
        let _ = std::fs::remove_dir_all(&path);
        {
            let mut store = SledStore::open(path.to_str().unwrap()).unwrap();
            store
                .append(&Event::CorrectionSet {
                    element: Element::Copper,
                    key: PropertyKey::ThermalConductivity,
                    factor: 0.95,
                })
                .unwrap();
            store
                .append(&Event::CorrectionSet {
                    element: Element::Iron,
                    key: PropertyKey::TensileStrength,
                    factor: 2.0,
                })
                .unwrap();
            assert_eq!(store.len(), 2);
        }
        // Reopen: events must survive and replay into identical live state.
        {
            let store = SledStore::open(path.to_str().unwrap()).unwrap();
            assert_eq!(store.len(), 2);
            let mut g = Hypergraph::new();
            for (_, ev) in store.iter() {
                g.apply(&ev);
            }
            assert_eq!(
                g.corrections
                    .get(Element::Copper, PropertyKey::ThermalConductivity),
                0.95
            );
            assert_eq!(
                g.corrections
                    .get(Element::Iron, PropertyKey::TensileStrength),
                2.0
            );
        }
        let _ = std::fs::remove_dir_all(&path);
    }

    #[test]
    fn sled_clear_empties_log() {
        let path = temp_path("clear");
        let _ = std::fs::remove_dir_all(&path);
        let mut store = SledStore::open(path.to_str().unwrap()).unwrap();
        store
            .append(&Event::CorrectionSet {
                element: Element::Carbon,
                key: PropertyKey::Density,
                factor: 1.1,
            })
            .unwrap();
        assert_eq!(store.len(), 1);
        store.clear().unwrap();
        assert_eq!(store.len(), 0);
        let _ = std::fs::remove_dir_all(&path);
    }
}
