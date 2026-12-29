([](int64_t value) -> int64_t {
    return value < 0 ? -1 : value > 0 ? 1 : 0;
})({{input.value}})
