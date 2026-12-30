#pragma once
#include <Arduino.h>
#include <stdint.h>

namespace pulse {
    void serial_begin(int64_t baud);
    int64_t serial_read();
    int64_t serial_available();
    void serial_print_int(int64_t value, bool new_line);
    void serial_print_bool(bool value, bool new_line);

    template <typename T>
    void serial_print(const T& value, bool new_line) {
        Serial.print(value);
        if (new_line) Serial.println();
    }
}
