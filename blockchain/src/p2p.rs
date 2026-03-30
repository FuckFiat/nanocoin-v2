use libp2p::{
    futures::StreamExt,
    identity, PeerId, Swarm,
    swarm::{SwarmEvent, SwarmBuilder},
    mdns::{Mdns, MdnsConfig, MdnsEvent},
    gossipsub::{self, IdentTopic, Gossipsub, GossipsubConfig, MessageAuthenticity},
};
use tokio::sync::mpsc;
use std::collections::HashSet;
use serde::{Serialize, Deserialize};
use tracing::{info, error};

pub struct P2PNetwork {
    swarm: Swarm<Behaviour>,
    peers: HashSet<PeerId>,
    topic: IdentTopic,
}

#[derive(NetworkBehaviour)]
struct Behaviour {
    mdns: Mdns,
    gossipsub: Gossipsub,
}

impl P2PNetwork {
    pub async fn new() -> Result<Self, Box<dyn std::error::Error>> {
        let local_key = identity::Keypair::generate_ed25519();
        let local_peer_id = PeerId::from(local_key.public());
        
        info!("📡 P2P Node: {}", local_peer_id);
        
        let gossipsub_config = GossipsubConfig::default();
        let gossipsub = Gossipsub::new(
            MessageAuthenticity::Signed(local_key),
            gossipsub_config,
        )?;
        
        let mdns = Mdns::new(MdnsConfig::default()).await?;
        let behaviour = Behaviour { mdns, gossipsub };
        
        let swarm = SwarmBuilder::new(libp2p::tcp::TokioTcpConfig::new().boxed(), behaviour, local_peer_id)
            .build();
        
        let topic = IdentTopic::new("nanocoin-blocks");
        
        Ok(P2PNetwork { swarm, peers: HashSet::new(), topic })
    }
    
    pub async fn run(&mut self) {
        self.swarm.behaviour_mut().gossipsub.subscribe(&self.topic);
        self.swarm.listen_on("/ip4/0.0.0.0/tcp/3415".parse().unwrap()).unwrap();
        
        info!("🌐 P2P on port 3415");
        
        loop {
            match self.swarm.select_next_some().await {
                SwarmEvent::Behaviour(BehaviourEvent::Mdns(MdnsEvent::Discovered(peers))) => {
                    for (peer_id, _addr) in peers {
                        info!("🔍 Peer: {}", peer_id);
                        self.peers.insert(peer_id);
                    }
                }
                SwarmEvent::Behaviour(BehaviourEvent::Gossipsub(gossipsub::Event::Message { message, .. })) => {
                    let data = String::from_utf8_lossy(&message.data);
                    info!("📨 Block: {}", data);
                }
                _ => {}
            }
        }
    }
}
