{
    const int64_t value = {{input.value}};
    uint64_t magnitude = value < 0 ? static_cast<uint64_t>(-(value + 1)) + 1 : static_cast<uint64_t>(value);
    char buffer[20];
    char* cursor = buffer + sizeof(buffer);
    do {
        *--cursor = static_cast<char>('0' + magnitude % 10);
        magnitude /= 10;
    } while (magnitude != 0);
    if (value < 0) {
        *--cursor = '-';
    }
    Serial.write(reinterpret_cast<const uint8_t*>(cursor), static_cast<size_t>(buffer + sizeof(buffer) - cursor));
    if ({{input.new_line}}) {
        Serial.println();
    }
}
