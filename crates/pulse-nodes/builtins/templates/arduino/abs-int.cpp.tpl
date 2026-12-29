([](int64_t value) -> int64_t {
    if (value == INT64_MIN) return INT64_MIN;
    return value < 0 ? -value : value;
})({{input.value}})
