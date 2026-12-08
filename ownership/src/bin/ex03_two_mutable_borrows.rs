fn main() {
    let mut x = String::from("Hello");
    let y = &mut x;
    // let z = &mut x;
    // error[E0499]: cannot borrow 'x' as mutable more than once at a time
    // → Rust에서 x의 가변 레퍼런스는 오직 하나여야 합니다.
    // C++ 비교:
    //   std::string x = "Hello";
    //   std::string& y = x;
    //   std::string& z = x;   // 컴파일 OK. 수정 가능한 별칭(alias)을 몇 개든 만들 수 있음.
    //   - y.append("!"); 후 z도 바로 변경된 값을 봄 → 단일 스레드에선 "그냥 동작".
    //   - 문제는 별칭 + 수정이 겹칠 때:
    //       auto it = x.begin(); x += "...";  // 재할당 → it 무효화 → UB
    //       const char* p = y.c_str(); z.clear();  // p가 가리키는 내용이 바뀜/무효화
    //   - 스레드 간에 공유하면 data race(UB)이지만 컴파일러는 경고하지 않음.
    //   Rust 차이점:
    //   - 같은 시점에 &mut는 하나만, 또는 &는 여러 개 — 둘 중 하나만 허용 (aliasing XOR mutation).
    //   - 이 규칙으로 반복자 무효화, dangling 포인터, data race를 컴파일 타임에 차단.
    //   - "같은 시점"은 스코프가 아니라 실제 사용 구간(NLL) 기준:
    //       y를 마지막으로 쓴 뒤라면 let z = &mut x;는 허용됨.
    //   - 컴파일러가 &mut의 독점성을 알기 때문에 C++의 restrict 같은 최적화를 자동으로 적용 가능.
    
    //println!("{} {}", y, z);
    println!("{}", y); // y의 마지막 사용, 즉 컴파일러가 판단하는 y의 마지막 사용 구간
    let z = &mut x;
    println!("{}", z);
}