([](int64_t value, int64_t lower, int64_t upper) -> int64_t {
    if (lower > upper) {
        const int64_t temporary = lower;
        lower = upper;
        upper = temporary;
    }
    return value < lower ? lower : value > upper ? upper : value;
})({{input.value}}, {{input.min}}, {{input.max}})
