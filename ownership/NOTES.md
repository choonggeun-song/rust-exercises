# Ownership 노트

- **ex01_move_into_function**: 값을 함수에 넘기면 기본이 move라서 원래 변수는 무효가 되고 drop은 새 소유자에서 정확히 한 번만 일어난다 (C++은 기본이 copy이고, `std::move` 후에도 변수가 남아 소멸자가 호출됨).
