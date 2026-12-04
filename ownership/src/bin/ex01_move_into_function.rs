fn dummy(x: String) {
    println!("{}", x);
}

fn main() {
    let x = String::from("Hello");
    dummy(x);
    // println!("{}", x);
    // error[E0382]: borrow of moved value: 'x'
    // → x는 더 이상 유효하지 않음. dummy 함수 내에서 x는 삭제됨
    // C++ 비교:
    //   void dummy(std::string x);
    //   - dummy(x)            → 깊은 복사(copy ctor). 호출 후에도 x 그대로 사용 가능.
    //   - dummy(std::move(x)) → Rust의 dummy(x)와 비슷 (move ctor).
    //       하지만 C++의 x는 "유효하지만 미지정 상태"로 남고, 계속 사용해도 컴파일됨.
    //       main 끝에서 x의 소멸자도 여전히 호출됨.
    //   Rust 차이점:
    //   - 기본 동작이 move (C++은 기본이 copy). 복사가 필요하면 명시적으로 x.clone().
    //   - move 후 x 사용은 컴파일 에러 → use-after-move를 컴파일 타임에 차단.
    //   - moved-from 객체가 없음: drop은 새 소유자(dummy의 매개변수)에서 단 한 번만 실행.
}