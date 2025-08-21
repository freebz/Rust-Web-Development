// 코드 2-23 러스트의 퓨처 트레이트 (https://doc.rust-lang.org/std/future/trait.Future.html, https://doc.rust-lang.org/src/core/future/future.rs.html#37-106)

pub trait Future {
    type Output;

    fn poll(self: Pin<&mut Self>, cs: &mut Context<'_>)
        -> Poll<Self::Output>;
}