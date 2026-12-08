fn dummy(y: &String) {
    // y.push_str(" world!");
    // error[E0596]: cannot borrow `*y` as mutable, as it is behind a `&` reference
    // → y는 불변 레퍼런스이기에 수정할 수 없음
    // C++ 비교:
    //   void dummy(const std::string& y);
    //   - y.append(" world!") → C++도 컴파일 에러 (const 객체에 non-const 멤버 호출).
    //   - 하지만 const_cast<std::string&>(y)로 const를 벗겨내면 수정이 컴파일됨
    //     (원본이 진짜 const 객체면 UB). mutable 멤버도 const 안에서 수정 가능.
    //   - void dummy(std::string& y) 처럼 const를 빼면 기본이 "수정 가능한 참조".
    //   - 호출부 dummy(x)만 봐서는 값 전달인지 참조 전달인지 알 수 없음.
    //   Rust 차이점:
    //   - 기본이 불변: &T는 읽기 전용, 수정하려면 명시적으로 &mut T (C++은 const를 붙여야 불변).
    //   - 호출부에서도 &x / &mut x로 빌림 종류가 드러남.
    //   - const_cast 같은 탈출구가 없음. &T 뒤에서 수정하려면 Cell/RefCell 같은
    //     내부 가변성 타입을 써야 하고, 그 사실이 타입에 드러남.
    //   - &T가 살아 있는 동안 원본은 어떤 경로로도 수정되지 않음이 보장됨
    //     (C++ const&는 "내가 못 바꿈"일 뿐, 다른 별칭을 통한 변경은 막지 못함).
    //   - 고치려면: fn dummy(y: &mut String), let mut x, dummy(&mut x).
    println!("{}", y);
}

fn main() {
    let x = String::from("Hello");
    dummy(&x);
    println!("{}", x);
}