use chrono::prelude::*;
use sha2::{Sha256, Digest};
use serde::{Serialize, Deserialize};

// === 1. A Estrutura do Bloco ===
#[derive(Debug, Clone, Serialize, Deserialize)]
struct Block {
    index: u64,
    timestamp: u128,
    data: String,        // Em uma chain real, aqui iriam as transações
    previous_hash: String,
    hash: String,
    nonce: u64,          // O número mágico que os mineradores tentam descobrir
}

impl Block {
    // Cria um novo bloco (ainda sem minerar)
    fn new(index: u64, data: String, previous_hash: String) -> Self {
        let timestamp = Utc::now().timestamp_millis() as u128;
        
        let mut block = Block {
            index,
            timestamp,
            data,
            previous_hash,
            hash: String::new(), // Hash vazio por enquanto
            nonce: 0,
        };
        
        // Mina o bloco antes de devolver
        block.mine_block();
        block
    }

    // Calcula o Hash do bloco atual (O DNA do bloco)
    fn calculate_hash(&self) -> String {
        // Junta todos os dados em um textão JSON
        let block_data = serde_json::json!({
            "index": self.index,
            "timestamp": self.timestamp,
            "data": self.data,
            "previous_hash": self.previous_hash,
            "nonce": self.nonce,
        });

        // Aplica o algoritmo SHA-256
        let mut hasher = Sha256::new();
        hasher.update(block_data.to_string());
        hex::encode(hasher.finalize())
    }

    // A Mineração (Proof of Work)
    // Tenta achar um hash que comece com "00" (Dificuldade baixa para teste)
    fn mine_block(&mut self) {
        let target = "00"; // Dificuldade: O hash TEM que começar com 00
        
        println!("⛏️  Minerando bloco {}...", self.index);
        
        // Loop infinito até achar o hash correto
        loop {
            self.hash = self.calculate_hash();
            
            // Se o hash começar com "00", ganhamos!
            if self.hash.starts_with(target) {
                println!("✅ Bloco minerado! Hash: {}", self.hash);
                break;
            }
            
            // Se não, muda o 'nonce' e tenta de novo
            self.nonce += 1;
        }
    }
}

// === 2. A Estrutura da Blockchain ===
struct Blockchain {
    chain: Vec<Block>,
}

impl Blockchain {
    fn new() -> Self {
        // Toda blockchain precisa do "Genesis Block" (o primeiro de todos)
        let genesis_block = Block::new(0, "Genesis Block".to_string(), "0".to_string());
        
        Blockchain {
            chain: vec![genesis_block],
        }
    }

    // Adiciona um novo bloco à corrente
    fn add_block(&mut self, data: String) {
        // Pega a referência do último bloco para obter o hash dele
        let previous_block = self.chain.last().unwrap();
        let previous_hash = previous_block.hash.clone();
        
        // Cria o novo bloco (isso vai disparar a mineração)
        let new_block = Block::new(
            self.chain.len() as u64,
            data,
            previous_hash
        );

        self.chain.push(new_block);
    }
    
    // Valida se a blockchain é íntegra (Segurança)
    fn is_valid(&self) -> bool {
        for i in 1..self.chain.len() {
            let current = &self.chain[i];
            let previous = &self.chain[i - 1];

            // 1. Verifica se o hash do bloco atual ainda é válido (se alguém mudou os dados, o hash muda)
            if current.hash != current.calculate_hash() {
                println!("❌ Erro: Hash inválido no bloco {}", current.index);
                return false;
            }

            // 2. Verifica se o bloco atual aponta corretamente para o anterior
            if current.previous_hash != previous.hash {
                println!("❌ Erro: Elo quebrado entre bloco {} e {}", previous.index, current.index);
                return false;
            }
        }
        true
    }
}

fn main() {
    let mut zanvexis_coin = Blockchain::new();

    println!("🔗 Iniciando Zanvexis Chain...\n");

    // Vamos adicionar blocos (Isso vai minerar cada um)
    zanvexis_coin.add_block("Transação: Vitalik enviou 5 BTC para Satoshi".to_string());
    zanvexis_coin.add_block("Transação: Compra de NFT Rustacean".to_string());

    println!("\n🔍 Verificando integridade da chain...");
    if zanvexis_coin.is_valid() {
        println!("🟢 Blockchain é Válida e Segura!");
    } else {
        println!("🔴 Blockchain Corrompida!");
    }

    println!("\n📜 Exibindo a Chain completa:");
    println!("{}", serde_json::to_string_pretty(&zanvexis_coin.chain).unwrap());
}