([](int64_t a, int64_t b) -> int64_t {
    const uint64_t result = static_cast<uint64_t>(a) + static_cast<uint64_t>(b);
    return result <= static_cast<uint64_t>(INT64_MAX)
        ? static_cast<int64_t>(result)
        : -1 - static_cast<int64_t>(UINT64_MAX - result);
})({{input.a}}, {{input.b}})
