//! OAuth2 令牌管理。令牌存储在 Rust 后端（AES-256-GCM 加密）。

use aes_gcm::aead::{Aead, KeyInit};
use aes_gcm::{Aes256Gcm, Nonce};
use serde::{Deserialize, Serialize};
use rand::Rng;
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::path::PathBuf;

/// OAuth2 令牌。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OAuthToken {
    pub access_token: String,
    pub refresh_token: Option<String>,
    pub expires_at: Option<i64>,
    pub token_type: String,
    pub scope: String,
}

/// 令牌存储。
pub struct TokenStore {
    path: PathBuf,
    cipher: Aes256Gcm,
}

impl TokenStore {
    /// 创建令牌存储。密钥自动生成/加载。
    pub fn new(base_dir: &std::path::Path) -> Self {
        let key_path = base_dir.join("connectors").join("token.key");
        let key: [u8; 32] = if key_path.exists() {
            let data = std::fs::read(&key_path).unwrap_or_default();
            if data.len() == 32 { data.try_into().unwrap() } else { Self::generate_key(&key_path) }
        } else {
            Self::generate_key(&key_path)
        };
        let cipher = Aes256Gcm::new_from_slice(&key).expect("AES-256 key");
        Self { path: base_dir.join("connectors").join("tokens.enc"), cipher }
    }

    fn generate_key(path: &std::path::Path) -> [u8; 32] {
        let mut key = [0u8; 32];
        rand::rng().fill(&mut key);
        if let Some(p) = path.parent() { let _ = std::fs::create_dir_all(p); }
        let _ = std::fs::write(path, &key);
        key
    }

    /// 存储令牌。
    pub fn store(&self, provider: &str, token: &OAuthToken) -> anyhow::Result<()> {
        let mut store: HashMap<String, OAuthToken> = self.load_all()?;
        store.insert(provider.to_string(), token.clone());
        self.save_all(&store)
    }

    /// 读取令牌。
    pub fn load(&self, provider: &str) -> anyhow::Result<Option<OAuthToken>> {
        let store = self.load_all()?;
        Ok(store.get(provider).cloned())
    }

    /// 删除令牌。
    pub fn delete(&self, provider: &str) -> anyhow::Result<()> {
        let mut store = self.load_all()?;
        store.remove(provider);
        self.save_all(&store)
    }

    fn load_all(&self) -> anyhow::Result<HashMap<String, OAuthToken>> {
        if !self.path.exists() { return Ok(HashMap::new()); }
        let data = std::fs::read(&self.path)?;
        let nonce = Nonce::from_slice(&data[..12]);
        let ct = &data[12..];
        let plain = self.cipher.decrypt(nonce, ct)
            .map_err(|e| anyhow::anyhow!("aes decrypt failed: {e}"))?;
        Ok(serde_json::from_slice(&plain)?)
    }

    fn save_all(&self, store: &HashMap<String, OAuthToken>) -> anyhow::Result<()> {
        if let Some(p) = self.path.parent() { std::fs::create_dir_all(p)?; }
        let json = serde_json::to_vec(store)?;
        let nonce = rand::random::<[u8; 12]>();
        let ct = self.cipher.encrypt(Nonce::from_slice(&nonce), json.as_ref())
            .map_err(|e| anyhow::anyhow!("aes encrypt failed: {e}"))?;
        let mut out = nonce.to_vec();
        out.extend_from_slice(&ct);
        Ok(std::fs::write(&self.path, &out)?)
    }
}

/// OAuth2 授权 URL 构建。
pub fn build_authorize_url(provider: &str, redirect_uri: &str, state: &str) -> String {
    match provider {
        "gitee" => format!("https://gitee.com/oauth/authorize?client_id={{CLIENT_ID}}&redirect_uri={redirect_uri}&response_type=code&state={state}"),
        "feishu" => format!("https://open.feishu.cn/open-apis/authen/v1/index?redirect_uri={redirect_uri}&state={state}&app_id={{APP_ID}}"),
        "wecom" => format!("https://open.work.weixin.qq.com/wwopen/sso/qrConnect?appid={{APP_ID}}&agentid={{AGENT_ID}}&redirect_uri={redirect_uri}&state={state}"),
        _ => String::new(),
    }
}
