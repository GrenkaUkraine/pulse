#include <pulse/signal.h>

namespace pulse {
    int64_t median(Int64Array values) {
        if (values.size == 0) return 0;

        const size_t lowerIndex = (values.size - 1) / 2;
        const size_t upperIndex = values.size / 2;
        int64_t lower = 0;
        int64_t upper = 0;
        bool foundLower = false;
        bool foundUpper = false;

        for (size_t i = 0; i < values.size; ++i) {
            const int64_t candidate = values.data[i];
            size_t less = 0;
            size_t equal = 0;
            for (size_t j = 0; j < values.size; ++j) {
                if (values.data[j] < candidate) ++less;
                if (values.data[j] == candidate) ++equal;
            }
            if (less <= lowerIndex && lowerIndex < less + equal) {
                lower = candidate;
                foundLower = true;
            }
            if (less <= upperIndex && upperIndex < less + equal) {
                upper = candidate;
                foundUpper = true;
            }
            if (foundLower && foundUpper) break;
        }

        if ((lower < 0) != (upper < 0)) return (lower + upper) / 2;
        return lower / 2 + upper / 2 + (lower % 2 + upper % 2) / 2;
    }
}
