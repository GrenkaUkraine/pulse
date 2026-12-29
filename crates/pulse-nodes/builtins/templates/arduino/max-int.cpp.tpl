([](int64_t a, int64_t b) -> int64_t {
    return a > b ? a : b;
})({{input.a}}, {{input.b}})
