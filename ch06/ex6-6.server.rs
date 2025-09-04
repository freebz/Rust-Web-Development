// 코드 6-6 Warp 소스 코드 내의 tracing::info로 로깅하는 부분

...
{
    /// Run this `Server` forever on the current thread.
    ...
    pub async fn run(self, addr: impl Into<SocketAddr>) {
        let (addr, fut) = self.bind_ephemeral(addr);
        let span = tracing::info_span!("Server::run", ?addr);
        tracing::info!(parent: &span, "listening on http://{}", addr);

        fut.instrument(span).await;
    }
    ...
}
...