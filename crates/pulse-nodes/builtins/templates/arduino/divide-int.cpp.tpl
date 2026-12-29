([](int64_t a, int64_t b) -> int64_t {
    if (b == 0) return 0;
    if (a == INT64_MIN && b == -1) return INT64_MIN;
    return a / b;
})({{input.a}}, {{input.b}})
