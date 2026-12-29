([](int64_t a, int64_t b) -> int64_t {
    if (b == 0 || (a == INT64_MIN && b == -1)) return 0;
    return a % b;
})({{input.a}}, {{input.b}})
