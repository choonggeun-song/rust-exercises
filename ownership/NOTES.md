# Ownership 노트

- **ex01_move_into_function**: 값을 함수에 넘기면 기본이 move라서 원래 변수는 무효가 되고 drop은 새 소유자에서 정확히 한 번만 일어난다 (C++은 기본이 copy이고, `std::move` 후에도 변수가 남아 소멸자가 호출됨).
- **ex02_mutate_through_shared_ref**: `&T`(불변 참조)로는 값을 수정할 수 없고(E0596), 수정하려면 `&mut T`와 `let mut`, 호출부의 `&mut x`가 모두 명시적으로 필요하다 (C++은 참조의 기본이 수정 가능이라 `const`를 붙여야 하고, `const_cast`로 벗겨낼 수도 있으며, `const&`가 다른 별칭을 통한 변경까지 막아주지는 않음).
