use cipherstash_client::{
    ZeroKMS,
    credentials::ServiceCredentials,
    encryption::{Plaintext, TryFromPlaintext},
    zerokms::{ClientKey, EncryptedRecord},
};
use serde::Deserialize;
use std::collections::HashMap;
use uuid::Uuid;

#[derive(Debug, Deserialize)]
pub struct Cpix {
    #[allow(dead_code)]
    schema_version: u8,
    pub rules: Vec<Rule>,
}

impl Cpix {
    pub async fn unseal_all(
        &self,
        client: &ZeroKMS<ServiceCredentials, ClientKey>,
    ) -> anyhow::Result<Vec<Key>> {
        let decrypted = client
            .decrypt(self.encrypted_records()?, None, None, None)
            .await?;

        decrypted
            .into_iter()
            .map(|d| {
                Plaintext::from_slice(&d)
                    .and_then(String::try_from_plaintext)
                    .map_err(anyhow::Error::from)
                    .and_then(|s| serde_json::from_str(&s).map_err(anyhow::Error::from))
            })
            .collect()
    }

    fn encrypted_records(&self) -> anyhow::Result<Vec<EncryptedRecord>> {
        self.rules
            .iter()
            .map(|r| {
                r.sealed_key
                    .as_ref()
                    .ok_or(anyhow::anyhow!("No sealed key found"))
            })
            .map(|sk| sk.and_then(|sk| sk.encrypted_record()))
            .collect()
    }
}

#[derive(Debug, Deserialize)]
pub struct Rule {
    #[allow(dead_code)]
    index: u32,
    #[allow(dead_code)]
    filter: String,
    #[allow(dead_code)]
    scheme: String,
    #[allow(dead_code)]
    kid: Uuid,
    #[allow(dead_code)]
    iv: String,
    sealed_key: Option<SealedKey>,
    #[allow(dead_code)]
    pssh: HashMap<String, String>,
}

#[derive(Debug, Deserialize)]
#[serde(transparent)]
struct SealedKey(String);

impl SealedKey {
    fn encrypted_record(&self) -> anyhow::Result<EncryptedRecord> {
        EncryptedRecord::from_mp_base85(&self.0).map_err(From::from)
    }
}

#[derive(Deserialize)]
pub struct Key {
    #[allow(dead_code)]
    iv: String,
    #[allow(dead_code)]
    key: String,
}

// Don't accidentally print the key
opaque_debug::implement!(Key);
