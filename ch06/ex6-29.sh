# 코드 6-29 LLDB로 웹 서비스를 시작하고 중단점 사용하기

cargo build  # ---- 1 단계
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.27s
lldb target/debug/practical-rust-book  # ---- 2 단계
(lldb) target create "target/debug/practical-rust-book"
Current executable set to '/private/tmp/practical-rust-book/target/debug/practical-rust-book' (arm64).
(lldb) b add_question  # ---- 3 단계
Breakpoint 1: where = practical-rust-book`practical_rust_book::routes::question::add_question::had68be34562d66bd + 48 at question.rs:39:48, address = 0x000000010000fa5c
(lldb) breakpoint list  # ---- 4 단계
Current breakpoints:
1: name = 'add_question', locations = 1
  1.1: where = practical-rust-book`practical_rust_book::routes::question::add_question::had68be34562d66bd + 48 at question.rs:39:48, address = practical-rust-book[0x000000010000fa5c], unresolved, hit count = 0 

(lldb) r  # ---- 5 단계
Process 54327 launched: '/Users/user/env/workspace/Rust Web Development/ch06/ch_06/target/debug/practical-rust-book' (arm64)
2025-09-04T05:54:45.056526Z  INFO get_questions request{method=POST path=/questions id=8fcb14c7-754d-4340-b318-c31e99fb90f6}: practical_rust_book: close time.busy=109µs time.idle=135µs
Process 54327 stopped  # ---- 7 단계
* thread #11, name = 'tokio-runtime-worker', stop reason = breakpoint 1.1
    frame #0: 0x000000010000fa5c practical-rust-book`practical_rust_book::routes::question::add_question::had68be34562d66bd(store=Store @ 0x000000017125d920, question=Question @ 0x000000017125d968) at question.rs:39:48
   36  	pub async fn add_question(
   37  	    store: Store,
   38  	    question: Question,
-> 39  	) -> Result<impl warp::Reply, warp::Rejection> {
   40  	    store
   41  	        .questions
   42  	        .write()
Target 0: (practical-rust-book) stopped.
(lldb) frame variable  # ---- 8 단계
...
  title = {
    vec = {
      buf = {
        inner = {
          ptr = {
            pointer ={...}
            _marker ={...}
          }
          cap = (__0 = 9)
          alloc = {}
        }
        _marker = {}
      }
      len = 9
    }
  }
  content = {
    vec = {
      buf = {
        inner = {
          ptr = {
            pointer ={...}
            _marker ={...}
          }
          cap = (__0 = 25)
          alloc = {}
        }
        _marker = {}
      }
      len = 25
    }
  }
  tags = {}
  }
}
(lldb) process continue  # ---- 9 단계