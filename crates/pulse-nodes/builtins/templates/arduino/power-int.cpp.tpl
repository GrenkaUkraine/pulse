([](int64_t base, int64_t exponent) -> int64_t {
    if (exponent < 0) return 0;
    uint64_t factor = static_cast<uint64_t>(base);
    uint64_t result = 1;
    uint64_t remaining = static_cast<uint64_t>(exponent);
    while (remaining != 0) {
        if ((remaining & 1) != 0) result *= factor;
        remaining >>= 1;
        factor *= factor;
    }
    return result <= static_cast<uint64_t>(INT64_MAX)
        ? static_cast<int64_t>(result)
        : -1 - static_cast<int64_t>(UINT64_MAX - result);
})({{input.base}}, {{input.exponent}})
