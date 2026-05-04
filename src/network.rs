/// Network system for LAN multiplayer (P2 feature)
use serde::{Deserialize, Serialize};

/// Network message for game state synchronization
#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum NetworkMessage {
    /// Player action at tick
    PlayerAction { tick: u64, action: u8 },
    /// Game state snapshot for validation
    StateSnapshot { tick: u64, checksum: u32 },
    /// Request resync from peer
    ResyncRequest { from_tick: u64 },
}

pub struct NetworkSystem {
    #[allow(dead_code)]
    peer_id: u32,
}

impl NetworkSystem {
    pub fn new(peer_id: u32) -> Self {
        Self { peer_id }
    }

    /// Serialize message to bytes
    pub fn serialize_message(msg: &NetworkMessage) -> Result<Vec<u8>, bincode::Error> {
        bincode::serialize(msg)
    }

    /// Deserialize bytes to message
    pub fn deserialize_message(bytes: &[u8]) -> Result<NetworkMessage, bincode::Error> {
        bincode::deserialize(bytes)
    }

    /// Calculate game state checksum for sync validation
    pub fn calculate_checksum(tick: u64, score: u32, level: u32) -> u32 {
        let mut hash: u32 = 5381;
        hash = hash.wrapping_mul(33).wrapping_add((tick & 0xFF) as u32);
        hash = hash.wrapping_mul(33).wrapping_add(score);
        hash = hash.wrapping_mul(33).wrapping_add(level);
        hash
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_network_system_creation() {
        let net = NetworkSystem::new(1);
        assert_eq!(net.peer_id, 1);
    }

    #[test]
    fn test_checksum_consistency() {
        let sum1 = NetworkSystem::calculate_checksum(100, 1000, 5);
        let sum2 = NetworkSystem::calculate_checksum(100, 1000, 5);
        assert_eq!(sum1, sum2);
    }
}
