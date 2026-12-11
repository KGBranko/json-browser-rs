#include "task_summary.h"

static void append_text(char **cursor, const char *text) {
    while (*text != '\0') {
        *(*cursor)++ = *text++;
    }
}

static void append_decimal(char **cursor, uint32_t value) {
    char digits[10];
    size_t count = 0;
    do {
        digits[count++] = (char)('0' + value % 10);
        value /= 10;
    } while (value != 0);
    while (count != 0) {
        *(*cursor)++ = digits[--count];
    }
}

bool exports_json_browser_ex1_calculation_summarize(
    uint32_t total, uint32_t completed, task_summary_string_t *ret,
    exports_json_browser_ex1_calculation_calculation_error_t *err) {
    if (completed > total) {
        *err = EXPORTS_JSON_BROWSER_EX1_CALCULATION_CALCULATION_ERROR_INVALID_COUNTS;
        return false;
    }

    uint32_t percent = total == 0 ? 0 : (uint32_t)(((uint64_t)completed * 100) / total);
    char buffer[80];
    char *cursor = buffer;
    append_text(&cursor, AUTHOR_PREFIX);
    append_decimal(&cursor, percent);
    append_text(&cursor, "%; remaining=");
    append_decimal(&cursor, total - completed);
    append_text(&cursor, ".");
    task_summary_string_dup_n(ret, buffer, (size_t)(cursor - buffer));
    return true;
}
