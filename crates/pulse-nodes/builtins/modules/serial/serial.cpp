#include <pulse/serial.h>

namespace pulse {
    void serial_begin(int64_t baud) { Serial.begin(static_cast<unsigned long>(baud)); }
    int64_t serial_read() { return Serial.read(); }
    int64_t serial_available() { return Serial.available(); }

    void serial_print_bool(bool value, bool new_line) {
        Serial.print(value ? "true" : "false");
        if (new_line) Serial.println();
    }

    void serial_print_int(int64_t value, bool new_line) {
        uint64_t magnitude = value < 0 ? static_cast<uint64_t>(-(value + 1)) + 1 : static_cast<uint64_t>(value);
        char buffer[20];
        char* cursor = buffer + sizeof(buffer);
        do {
            *--cursor = static_cast<char>('0' + magnitude % 10);
            magnitude /= 10;
        } while (magnitude != 0);
        if (value < 0) *--cursor = '-';
        Serial.write(reinterpret_cast<const uint8_t*>(cursor), static_cast<size_t>(buffer + sizeof(buffer) - cursor));
        if (new_line) Serial.println();
    }
}
