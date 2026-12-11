#include "task_summary.h"
#include <stdlib.h>
#include <string.h>

/* Decimal formatting is bounded (u32 has at most ten digits), with no I/O. */
#if !defined(FIXTURE_OVERSIZED)
static char *append_number(char *out, uint32_t value) {
    char digits[10];
    size_t count = 0;
    do {
        digits[count++] = (char)('0' + value % 10);
        value /= 10;
    } while (value != 0);
    while (count != 0) {
        *out++ = digits[--count];
    }
    return out;
}

static char *append_text(char *out, const char *text) {
    size_t length = strlen(text);
    memcpy(out, text, length);
    return out + length;
}
#endif

bool exports_json_browser_ex1_calculation_summarize(
    uint32_t total, uint32_t completed, task_summary_string_t *ret,
    exports_json_browser_ex1_calculation_calculation_error_t *err) {
#if defined(FIXTURE_TRAP)
    __builtin_trap();
#elif defined(FIXTURE_LOOP)
    for (;;) {
        __asm__ volatile("");
    }
#elif defined(FIXTURE_MEMORY)
    /* Another 32 MiB must exceed the unchanged host's 16 MiB ceiling. */
    if (__builtin_wasm_memory_grow(0, 512) != (size_t)-1) {
        __builtin_trap();
    }
#endif
    if (completed > total) {
        *err = EXPORTS_JSON_BROWSER_EX1_CALCULATION_CALCULATION_ERROR_INVALID_COUNTS;
        return false;
    }

#if defined(FIXTURE_OVERSIZED)
    char oversized[2048];
    memset(oversized, 'x', sizeof(oversized));
    task_summary_string_dup_n(ret, oversized, sizeof(oversized));
#else
    /* Maximum normal summary, including prefix, fits comfortably in 96 bytes. */
    char summary[96];
    char *out = summary;
#if defined(VARIANT_B)
    out = append_text(out, "Summary C-B: ");
#endif
    if (total == 0) {
        out = append_text(out, "No tasks yet.");
    } else {
        uint32_t percent = (uint32_t)((uint64_t)completed * 100 / total);
        uint32_t remaining = total - completed;
        out = append_number(out, percent);
        out = append_text(out, "% complete; ");
        out = append_number(out, remaining);
        out = append_text(out, remaining == 1 ? " task remaining." : " tasks remaining.");
    }
    /* Generated post-return frees the returned buffer, so return an owned copy. */
    task_summary_string_dup_n(ret, summary, (size_t)(out - summary));
#endif
    return true;
}
