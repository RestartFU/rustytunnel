use anyhow::Result;
use async_trait::async_trait;
#[async_trait]
pub trait Transport: Send + Sync + 'static {
    async fn receive(&self) -> Result<Vec<u8>>;
    async fn send(&self, data: &[u8]) -> Result<()>;
    async fn close(&self) -> Result<()>;
    fn batch_header(&self) -> &[u8] {
        &[]
    }
    fn encrypted(&self) -> bool {
        false
    }
    fn peer_key(&self) -> Option<p384::PublicKey> {
        None
    }
}
#[async_trait]
impl Transport for rs_nethernet::Conn {
    async fn receive(&self) -> Result<Vec<u8>> {
        Ok(self.read_packet().await?.to_vec())
    }
    async fn send(&self, data: &[u8]) -> Result<()> {
        self.write(data).await?;
        Ok(())
    }
    async fn close(&self) -> Result<()> {
        self.close().await
    }
    fn batch_header(&self) -> &[u8] {
        self.batch_header()
    }
    fn encrypted(&self) -> bool {
        self.disable_encryption()
    }
    fn peer_key(&self) -> Option<p384::PublicKey> {
        self.public_key().map(|v| (*v).into())
    }
}
