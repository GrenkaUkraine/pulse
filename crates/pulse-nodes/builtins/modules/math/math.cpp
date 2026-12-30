#include <pulse/math.h>

namespace pulse {
    static int64_t signed_value(uint64_t value) {
        return value <= static_cast<uint64_t>(INT64_MAX) ? static_cast<int64_t>(value) : -1 - static_cast<int64_t>(UINT64_MAX - value);
    }

    int64_t divide_int(int64_t a, int64_t b) {
        if (b == 0) return 0;
        if (a == INT64_MIN && b == -1) return INT64_MIN;
        return a / b;
    }

    int64_t modulo_int(int64_t a, int64_t b) {
        if (b == 0 || (a == INT64_MIN && b == -1)) return 0;
        return a % b;
    }

    int64_t negate_int(int64_t value) {
        return value == INT64_MIN ? INT64_MIN : -value;
    }

    int64_t abs_int(int64_t value) {
        if (value == INT64_MIN) return INT64_MIN;
        return value < 0 ? -value : value;
    }

    int64_t min_int(int64_t a, int64_t b) { return a < b ? a : b; }
    int64_t max_int(int64_t a, int64_t b) { return a > b ? a : b; }

    int64_t clamp_int(int64_t value, int64_t min, int64_t max) {
        if (min > max) { const int64_t temporary = min; min = max; max = temporary; }
        return value < min ? min : value > max ? max : value;
    }

    int64_t sign_int(int64_t value) { return value < 0 ? -1 : value > 0 ? 1 : 0; }

    int64_t power_int(int64_t base, int64_t exponent) {
        if (exponent < 0) return 0;
        uint64_t factor = static_cast<uint64_t>(base);
        uint64_t result = 1;
        uint64_t remaining = static_cast<uint64_t>(exponent);
        while (remaining != 0) {
            if ((remaining & 1) != 0) result *= factor;
            remaining >>= 1;
            factor *= factor;
        }
        return signed_value(result);
    }
}
