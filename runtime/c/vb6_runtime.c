//! VB6 Open Runtime x64 C support library.
//! Clean-room implementation of observable VB6 runtime behaviors.

#include <windows.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <ctype.h>
#include <stdint.h>
#include <math.h>

void vb6_init(void) {
    CoInitializeEx(NULL, COINIT_APARTMENTTHREADED);
}

void vb6_shutdown(void) {
    CoUninitialize();
}

void* vb6_load_api(const char* dll_name, const char* proc_name) {
    if (!dll_name || !proc_name) return NULL;
    HMODULE hMod = GetModuleHandleA(dll_name);
    if (!hMod) {
        hMod = LoadLibraryA(dll_name);
    }
    if (!hMod) return NULL;
    return (void*)GetProcAddress(hMod, proc_name);
}

// ============================================================================
// Structured Error Handling & VBA._ErrObject (Hito 19)
// ============================================================================

typedef struct {
    int32_t number;
    char source[256];
    char description[512];
    char help_file[256];
    int32_t help_context;
} Vb6ErrState;

static Vb6ErrState s_err = { 0, "", "", "", 0 };

static const char* vb6_err_default_description(int32_t number) {
    switch (number) {
        case 0: return "";
        case 5: return "Invalid procedure call or argument";
        case 6: return "Overflow";
        case 7: return "Out of memory";
        case 9: return "Subscript out of range";
        case 11: return "Division by zero";
        case 13: return "Type mismatch";
        case 52: return "Bad file name or number";
        case 53: return "File not found";
        case 54: return "Bad file mode";
        case 55: return "File already open";
        case 58: return "File already exists";
        case 62: return "Input past end of file";
        case 67: return "Too many files";
        case 75: return "Path/File access error";
        case 76: return "Path not found";
        case 91: return "Object variable or With block variable not set";
        case 424: return "Object required";
        case 429: return "ActiveX component can't create object";
        case 438: return "Object doesn't support this property or method";
        default: return "Application-defined or object-defined error";
    }
}

void vb6_err_clear(void) {
    s_err.number = 0;
    s_err.source[0] = '\0';
    s_err.description[0] = '\0';
    s_err.help_file[0] = '\0';
    s_err.help_context = 0;
}

void vb6_err_raise(int32_t number, const char* source, const char* description, const char* help_file, int32_t help_context) {
    s_err.number = number;
    if (source && source[0] != '\0') {
        strncpy_s(s_err.source, sizeof(s_err.source), source, _TRUNCATE);
    } else {
        s_err.source[0] = '\0';
    }
    if (description && description[0] != '\0') {
        strncpy_s(s_err.description, sizeof(s_err.description), description, _TRUNCATE);
    } else {
        strncpy_s(s_err.description, sizeof(s_err.description), vb6_err_default_description(number), _TRUNCATE);
    }
    if (help_file && help_file[0] != '\0') {
        strncpy_s(s_err.help_file, sizeof(s_err.help_file), help_file, _TRUNCATE);
    } else {
        s_err.help_file[0] = '\0';
    }
    s_err.help_context = help_context;
}

int32_t vb6_err_get_number(void) {
    return s_err.number;
}

void vb6_err_set_number(int32_t number) {
    s_err.number = number;
}

const char* vb6_err_get_source(void) {
    return s_err.source;
}

void vb6_err_set_source(const char* source) {
    if (source) {
        strncpy_s(s_err.source, sizeof(s_err.source), source, _TRUNCATE);
    } else {
        s_err.source[0] = '\0';
    }
}

const char* vb6_err_get_description(void) {
    return s_err.description;
}

void vb6_err_set_description(const char* description) {
    if (description) {
        strncpy_s(s_err.description, sizeof(s_err.description), description, _TRUNCATE);
    } else {
        s_err.description[0] = '\0';
    }
}

const char* vb6_err_get_help_file(void) {
    return s_err.help_file;
}

void vb6_err_set_help_file(const char* help_file) {
    if (help_file) {
        strncpy_s(s_err.help_file, sizeof(s_err.help_file), help_file, _TRUNCATE);
    } else {
        s_err.help_file[0] = '\0';
    }
}

int32_t vb6_err_get_help_context(void) {
    return s_err.help_context;
}

void vb6_err_set_help_context(int32_t ctx) {
    s_err.help_context = ctx;
}

int32_t vb6_err_get_last_dll_error(void) {
    return (int32_t)GetLastError();
}

int32_t vb6_err_has_error(void) {
    return s_err.number != 0 ? 1 : 0;
}

void vb6_err_unhandled(void) {
    fprintf(stderr, "Run-time error '%d': %s\n", s_err.number, s_err.description);
    fflush(stderr);
    exit(1);
}

int vb6_msgbox(const char* prompt, const char* title, unsigned int buttons) {
    const char* mock = getenv("VB7_MSGBOX_MOCK");
    if (mock && mock[0] != '\0') {
        return atoi(mock);
    }
    if (!title || title[0] == '\0') {
        title = "ViBa7 Application";
    }
    if (!prompt) {
        prompt = "";
    }
    return MessageBoxA(NULL, prompt, title, buttons);
}

void vb6_debug_print(const char* msg) {
    if (msg) {
        printf("%s\n", msg);
        fflush(stdout);
        OutputDebugStringA(msg);
    }
}

void vb6_debug_print_i8(unsigned char val) {
    printf("%u\n", (unsigned int)val);
    fflush(stdout);
    char buf[32];
    sprintf_s(buf, sizeof(buf), "%u\n", (unsigned int)val);
    OutputDebugStringA(buf);
}

void vb6_debug_print_i16(short val) {
    printf("%d\n", (int)val);
    fflush(stdout);
    char buf[32];
    sprintf_s(buf, sizeof(buf), "%d\n", (int)val);
    OutputDebugStringA(buf);
}

void vb6_debug_print_i32(int val) {
    printf("%d\n", val);
    fflush(stdout);
    char buf[32];
    sprintf_s(buf, sizeof(buf), "%d\n", val);
    OutputDebugStringA(buf);
}

void vb6_debug_print_i64(long long val) {
    printf("%lld\n", val);
    fflush(stdout);
    char buf[32];
    sprintf_s(buf, sizeof(buf), "%lld\n", val);
    OutputDebugStringA(buf);
}

void vb6_debug_print_f32(float val) {
    printf("%g\n", (double)val);
    fflush(stdout);
    char buf[64];
    sprintf_s(buf, sizeof(buf), "%g\n", (double)val);
    OutputDebugStringA(buf);
}

void vb6_debug_print_f64(double val) {
    printf("%g\n", val);
    fflush(stdout);
    char buf[64];
    sprintf_s(buf, sizeof(buf), "%g\n", val);
    OutputDebugStringA(buf);
}

// -------------------------------------------------------------
// VB6 Array Runtime Subsystem
// -------------------------------------------------------------

typedef struct {
    int lbound;
    int ubound;
    int count;
} Vb6ArrayBound;

typedef struct {
    void* data;
    int dims;
    int elem_size;
    Vb6ArrayBound bounds[4];
} Vb6Array;

void* vb6_array_create(int dims, const int* bounds_pairs, int elem_size) {
    if (dims <= 0 || dims > 4 || elem_size <= 0) {
        return NULL;
    }
    Vb6Array* arr = (Vb6Array*)malloc(sizeof(Vb6Array));
    if (!arr) return NULL;

    arr->dims = dims;
    arr->elem_size = elem_size;
    int total_elements = 1;

    for (int i = 0; i < dims; i++) {
        int lb = bounds_pairs[i * 2];
        int ub = bounds_pairs[i * 2 + 1];
        int count = (ub >= lb) ? (ub - lb + 1) : 0;
        arr->bounds[i].lbound = lb;
        arr->bounds[i].ubound = ub;
        arr->bounds[i].count = count;
        total_elements *= count;
    }

    arr->data = calloc(total_elements > 0 ? total_elements : 1, elem_size);
    return arr;
}

void* vb6_array_element_ptr(Vb6Array* arr, int dims, const int* indices) {
    if (!arr || !arr->data) return NULL;

    int offset = 0;
    for (int i = 0; i < dims && i < arr->dims; i++) {
        int idx = indices[i];
        if (idx < arr->bounds[i].lbound || idx > arr->bounds[i].ubound) {
            // Out of bounds: safely fallback to lower bound
            idx = arr->bounds[i].lbound;
        }
        int off = idx - arr->bounds[i].lbound;
        offset = offset * arr->bounds[i].count + off;
    }

    return (char*)arr->data + (offset * arr->elem_size);
}

int vb6_array_lbound(const Vb6Array* arr, int dim) {
    if (!arr) return 0;
    int d = (dim <= 0) ? 0 : (dim - 1);
    if (d >= arr->dims) return 0;
    return arr->bounds[d].lbound;
}

int vb6_array_ubound(const Vb6Array* arr, int dim) {
    if (!arr) return 0;
    int d = (dim <= 0) ? 0 : (dim - 1);
    if (d >= arr->dims) return 0;
    return arr->bounds[d].ubound;
}

void* vb6_array_redim(Vb6Array* arr, int dims, const int* bounds_pairs, int elem_size, int preserve) {
    if (!arr) {
        return vb6_array_create(dims, bounds_pairs, elem_size);
    }
    if (dims <= 0 || dims > 4 || elem_size <= 0) {
        return arr;
    }

    int new_total = 1;
    Vb6ArrayBound new_bounds[4];
    for (int i = 0; i < dims; i++) {
        int lb = bounds_pairs[i * 2];
        int ub = bounds_pairs[i * 2 + 1];
        int count = (ub >= lb) ? (ub - lb + 1) : 0;
        new_bounds[i].lbound = lb;
        new_bounds[i].ubound = ub;
        new_bounds[i].count = count;
        new_total *= count;
    }

    void* new_data = calloc(new_total > 0 ? new_total : 1, elem_size);
    if (preserve && arr->data) {
        int old_total = 1;
        for (int i = 0; i < arr->dims; i++) {
            old_total *= arr->bounds[i].count;
        }
        int copy_count = (old_total < new_total) ? old_total : new_total;
        if (copy_count > 0 && new_data) {
            memcpy(new_data, arr->data, copy_count * elem_size);
        }
    }

    if (arr->data) {
        free(arr->data);
    }
    arr->data = new_data;
    arr->dims = dims;
    arr->elem_size = elem_size;
    for (int i = 0; i < dims; i++) {
        arr->bounds[i] = new_bounds[i];
    }
    return arr;
}

void vb6_array_free(Vb6Array* arr) {
    if (arr) {
        if (arr->data) {
            free(arr->data);
        }
        free(arr);
    }
}

// -------------------------------------------------------------
// VB6 String Runtime Subsystem
// -------------------------------------------------------------

char* vb6_string_alloc(const char* s) {
    if (!s) return _strdup("");
    return _strdup(s);
}

void vb6_string_free(char* s) {
    if (s) {
        free(s);
    }
}

char* vb6_string_concat(const char* s1, const char* s2) {
    const char* str1 = s1 ? s1 : "";
    const char* str2 = s2 ? s2 : "";
    size_t len1 = strlen(str1);
    size_t len2 = strlen(str2);
    char* res = (char*)malloc(len1 + len2 + 1);
    if (!res) return NULL;
    memcpy(res, str1, len1);
    memcpy(res + len1, str2, len2);
    res[len1 + len2] = '\0';
    return res;
}

int vb6_string_len(const char* s) {
    if (!s) return 0;
    return (int)strlen(s);
}

char* vb6_string_left(const char* s, int count) {
    if (!s || count <= 0) return _strdup("");
    int len = (int)strlen(s);
    if (count > len) count = len;
    char* res = (char*)malloc(count + 1);
    if (!res) return NULL;
    memcpy(res, s, count);
    res[count] = '\0';
    return res;
}

char* vb6_string_right(const char* s, int count) {
    if (!s || count <= 0) return _strdup("");
    int len = (int)strlen(s);
    if (count > len) count = len;
    char* res = (char*)malloc(count + 1);
    if (!res) return NULL;
    memcpy(res, s + (len - count), count);
    res[count] = '\0';
    return res;
}

char* vb6_string_mid(const char* s, int start, int length) {
    if (!s || start <= 0) return _strdup("");
    int len = (int)strlen(s);
    if (start > len) return _strdup("");
    int idx = start - 1;
    int avail = len - idx;
    int take = (length < 0 || length > avail) ? avail : length;
    char* res = (char*)malloc(take + 1);
    if (!res) return NULL;
    memcpy(res, s + idx, take);
    res[take] = '\0';
    return res;
}

int vb6_string_instr(int start, const char* s, const char* search) {
    if (start <= 0) start = 1;
    if (!s || !search || !*search) return 0;
    int len = (int)strlen(s);
    if (start > len) return 0;
    const char* sub = strstr(s + (start - 1), search);
    if (!sub) return 0;
    return (int)(sub - s) + 1;
}

char* vb6_string_ucase(const char* s) {
    if (!s) return _strdup("");
    size_t len = strlen(s);
    char* res = (char*)malloc(len + 1);
    if (!res) return NULL;
    for (size_t i = 0; i < len; i++) {
        res[i] = (char)toupper((unsigned char)s[i]);
    }
    res[len] = '\0';
    return res;
}

char* vb6_string_lcase(const char* s) {
    if (!s) return _strdup("");
    size_t len = strlen(s);
    char* res = (char*)malloc(len + 1);
    if (!res) return NULL;
    for (size_t i = 0; i < len; i++) {
        res[i] = (char)tolower((unsigned char)s[i]);
    }
    res[len] = '\0';
    return res;
}

char* vb6_string_trim(const char* s) {
    if (!s) return _strdup("");
    while (*s && isspace((unsigned char)*s)) {
        s++;
    }
    if (!*s) return _strdup("");
    const char* end = s + strlen(s) - 1;
    while (end > s && isspace((unsigned char)*end)) {
        end--;
    }
    size_t len = (size_t)(end - s + 1);
    char* res = (char*)malloc(len + 1);
    if (!res) return NULL;
    memcpy(res, s, len);
    res[len] = '\0';
    return res;
}

char* vb6_string_ltrim(const char* s) {
    if (!s) return _strdup("");
    while (*s && isspace((unsigned char)*s)) {
        s++;
    }
    return _strdup(s);
}

char* vb6_string_rtrim(const char* s) {
    if (!s) return _strdup("");
    size_t len = strlen(s);
    if (len == 0) return _strdup("");
    const char* end = s + len - 1;
    while (end >= s && isspace((unsigned char)*end)) {
        end--;
    }
    size_t new_len = (size_t)(end - s + 1);
    char* res = (char*)malloc(new_len + 1);
    if (!res) return NULL;
    memcpy(res, s, new_len);
    res[new_len] = '\0';
    return res;
}

char* vb6_string_space(int count) {
    if (count <= 0) return _strdup("");
    char* res = (char*)malloc(count + 1);
    if (!res) return NULL;
    memset(res, ' ', count);
    res[count] = '\0';
    return res;
}

char* vb6_string_string(int count, const char* char_str) {
    if (count <= 0 || !char_str || !*char_str) return _strdup("");
    char ch = char_str[0];
    char* res = (char*)malloc(count + 1);
    if (!res) return NULL;
    memset(res, ch, count);
    res[count] = '\0';
    return res;
}

char* vb6_string_replace(const char* expression, const char* find, const char* replace_with) {
    if (!expression) return _strdup("");
    if (!find || !*find) return _strdup(expression);
    const char* repl = replace_with ? replace_with : "";
    size_t find_len = strlen(find);
    size_t repl_len = strlen(repl);

    int count = 0;
    const char* p = expression;
    while ((p = strstr(p, find)) != NULL) {
        count++;
        p += find_len;
    }
    if (count == 0) return _strdup(expression);

    size_t expr_len = strlen(expression);
    size_t new_len = expr_len + count * (repl_len - find_len);
    char* res = (char*)malloc(new_len + 1);
    if (!res) return NULL;

    char* dst = res;
    p = expression;
    while (*p) {
        const char* next_match = strstr(p, find);
        if (next_match == p) {
            memcpy(dst, repl, repl_len);
            dst += repl_len;
            p += find_len;
        } else if (next_match) {
            size_t chunk = (size_t)(next_match - p);
            memcpy(dst, p, chunk);
            dst += chunk;
            p = next_match;
        } else {
            size_t rest = strlen(p);
            memcpy(dst, p, rest);
            dst += rest;
            break;
        }
    }
    *dst = '\0';
    return res;
}

char* vb6_string_chr(int code) {
    char* res = (char*)malloc(2);
    if (!res) return NULL;
    res[0] = (char)(code & 0xFF);
    res[1] = '\0';
    return res;
}

int vb6_string_asc(const char* s) {
    if (!s || !*s) return 0;
    return (int)(unsigned char)s[0];
}

double vb6_string_val(const char* s) {
    if (!s) return 0.0;
    while (*s && isspace((unsigned char)*s)) s++;
    return atof(s);
}

char* vb6_string_str(double val) {
    char buf[64];
    if (val == (double)(long long)val) {
        if (val >= 0) {
            sprintf_s(buf, sizeof(buf), " %lld", (long long)val);
        } else {
            sprintf_s(buf, sizeof(buf), "%lld", (long long)val);
        }
    } else {
        if (val >= 0) {
            sprintf_s(buf, sizeof(buf), " %g", val);
        } else {
            sprintf_s(buf, sizeof(buf), "%g", val);
        }
    }
    return _strdup(buf);
}

char* vb6_str_from_i64(long long val) {
    char buf[32];
    sprintf_s(buf, sizeof(buf), "%lld", val);
    return _strdup(buf);
}

char* vb6_str_from_f64(double val) {
    char buf[64];
    sprintf_s(buf, sizeof(buf), "%g", val);
    return _strdup(buf);
}

char* vb6_str_from_bool(int val) {
    return _strdup(val ? "True" : "False");
}

short vb6_string_equal(const char* s1, const char* s2) {
    const char* str1 = s1 ? s1 : "";
    const char* str2 = s2 ? s2 : "";
    return (strcmp(str1, str2) == 0) ? -1 : 0;
}

int vb6_string_compare(const char* s1, const char* s2) {
    const char* str1 = s1 ? s1 : "";
    const char* str2 = s2 ? s2 : "";
    return strcmp(str1, str2);
}

// -------------------------------------------------------------
// VB6 Variant Runtime Subsystem
// -------------------------------------------------------------

#define VT_EMPTY    0
#define VT_NULL     1
#define VT_I2       2
#define VT_I4       3
#define VT_R4       4
#define VT_R8       5
#define VT_CY       6
#define VT_DATE     7
#define VT_BSTR     8
#define VT_DISPATCH 9
#define VT_ERROR    10
#define VT_BOOL     11
#define VT_VARIANT  12
#define VT_UNKNOWN  13
#define VT_DECIMAL  14
#define VT_I1       16
#define VT_UI1      17
#define VT_I8       20
#define VT_ARRAY    0x2000
#define VT_BYREF    0x4000

typedef struct {
    unsigned short vt;
    unsigned short reserved1;
    unsigned short reserved2;
    unsigned short reserved3;
    union {
        char cVal;
        unsigned char bVal;
        short iVal;
        int lVal;
        long long llVal;
        float fltVal;
        double dblVal;
        short boolVal;
        char* strVal;
        void* pArray;
        void* pObj;
        void* pVal;
        long long pad[2];
    } data;
} Vb6Variant;

void vb6_variant_init(Vb6Variant* v) {
    if (!v) return;
    memset(v, 0, sizeof(Vb6Variant));
    v->vt = VT_EMPTY;
}

void vb6_variant_clear(Vb6Variant* v) {
    if (!v) return;
    if (v->vt == VT_BSTR && v->data.strVal) {
        free(v->data.strVal);
        v->data.strVal = NULL;
    }
    memset(v, 0, sizeof(Vb6Variant));
    v->vt = VT_EMPTY;
}

void vb6_variant_copy(Vb6Variant* dest, const Vb6Variant* src) {
    if (!dest) return;
    if (dest == src) return;
    vb6_variant_clear(dest);
    if (!src) {
        dest->vt = VT_EMPTY;
        return;
    }
    memcpy(dest, src, sizeof(Vb6Variant));
    if (src->vt == VT_BSTR && src->data.strVal) {
        dest->data.strVal = _strdup(src->data.strVal);
    }
}

void vb6_variant_from_i8(Vb6Variant* v, char val) {
    if (!v) return;
    vb6_variant_clear(v);
    v->vt = VT_UI1;
    v->data.bVal = (unsigned char)val;
}

void vb6_variant_from_i16(Vb6Variant* v, short val) {
    if (!v) return;
    vb6_variant_clear(v);
    v->vt = VT_I2;
    v->data.iVal = val;
}

void vb6_variant_from_i32(Vb6Variant* v, int val) {
    if (!v) return;
    vb6_variant_clear(v);
    v->vt = VT_I4;
    v->data.lVal = val;
}

void vb6_variant_from_i64(Vb6Variant* v, long long val) {
    if (!v) return;
    vb6_variant_clear(v);
    v->vt = VT_I8;
    v->data.llVal = val;
}

void vb6_variant_from_f32(Vb6Variant* v, float val) {
    if (!v) return;
    vb6_variant_clear(v);
    v->vt = VT_R4;
    v->data.fltVal = val;
}

void vb6_variant_from_f64(Vb6Variant* v, double val) {
    if (!v) return;
    vb6_variant_clear(v);
    v->vt = VT_R8;
    v->data.dblVal = val;
}

void vb6_variant_from_bool(Vb6Variant* v, short val) {
    if (!v) return;
    vb6_variant_clear(v);
    v->vt = VT_BOOL;
    v->data.boolVal = val ? -1 : 0;
}

void vb6_variant_from_str(Vb6Variant* v, const char* s) {
    if (!v) return;
    vb6_variant_clear(v);
    v->vt = VT_BSTR;
    v->data.strVal = s ? _strdup(s) : _strdup("");
}

void vb6_variant_from_date(Vb6Variant* v, double val) {
    if (!v) return;
    vb6_variant_clear(v);
    v->vt = VT_DATE;
    v->data.dblVal = val;
}

void vb6_variant_from_empty(Vb6Variant* v) {
    if (!v) return;
    vb6_variant_clear(v);
    v->vt = VT_EMPTY;
}

void vb6_variant_from_null(Vb6Variant* v) {
    if (!v) return;
    vb6_variant_clear(v);
    v->vt = VT_NULL;
}

double vb6_variant_to_f64(const Vb6Variant* v) {
    if (!v) return 0.0;
    switch (v->vt & ~VT_ARRAY & ~VT_BYREF) {
        case VT_UI1: return (double)v->data.bVal;
        case VT_I2: return (double)v->data.iVal;
        case VT_I4: return (double)v->data.lVal;
        case VT_I8: return (double)v->data.llVal;
        case VT_R4: return (double)v->data.fltVal;
        case VT_R8:
        case VT_DATE: return v->data.dblVal;
        case VT_BOOL: return v->data.boolVal ? -1.0 : 0.0;
        case VT_BSTR: return v->data.strVal ? atof(v->data.strVal) : 0.0;
        default: return 0.0;
    }
}

int vb6_variant_to_i32(const Vb6Variant* v) {
    return (int)vb6_variant_to_f64(v);
}

short vb6_variant_to_i16(const Vb6Variant* v) {
    return (short)vb6_variant_to_f64(v);
}

char vb6_variant_to_i8(const Vb6Variant* v) {
    return (char)vb6_variant_to_f64(v);
}

long long vb6_variant_to_i64(const Vb6Variant* v) {
    if (v && v->vt == VT_I8) return v->data.llVal;
    return (long long)vb6_variant_to_f64(v);
}

float vb6_variant_to_f32(const Vb6Variant* v) {
    return (float)vb6_variant_to_f64(v);
}

short vb6_variant_to_bool(const Vb6Variant* v) {
    return (vb6_variant_to_f64(v) != 0.0) ? -1 : 0;
}

char* vb6_variant_to_str(const Vb6Variant* v) {
    if (!v) return _strdup("");
    switch (v->vt & ~VT_ARRAY & ~VT_BYREF) {
        case VT_EMPTY:
        case VT_NULL:
            return _strdup("");
        case VT_BSTR:
            return _strdup(v->data.strVal ? v->data.strVal : "");
        case VT_BOOL:
            return _strdup(v->data.boolVal ? "True" : "False");
        case VT_I8: {
            char buf[32];
            sprintf_s(buf, sizeof(buf), "%lld", v->data.llVal);
            return _strdup(buf);
        }
        case VT_UI1: {
            char buf[32];
            sprintf_s(buf, sizeof(buf), "%u", (unsigned int)v->data.bVal);
            return _strdup(buf);
        }
        case VT_I2: {
            char buf[32];
            sprintf_s(buf, sizeof(buf), "%d", (int)v->data.iVal);
            return _strdup(buf);
        }
        case VT_I4: {
            char buf[32];
            sprintf_s(buf, sizeof(buf), "%d", v->data.lVal);
            return _strdup(buf);
        }
        case VT_R4: {
            char buf[64];
            sprintf_s(buf, sizeof(buf), "%g", (double)v->data.fltVal);
            return _strdup(buf);
        }
        case VT_R8:
        case VT_DATE: {
            char buf[64];
            sprintf_s(buf, sizeof(buf), "%g", v->data.dblVal);
            return _strdup(buf);
        }
        default:
            return _strdup("");
    }
}

int vb6_variant_vartype(const Vb6Variant* v) {
    return v ? (int)v->vt : VT_EMPTY;
}

char* vb6_variant_typename(const Vb6Variant* v) {
    if (!v) return _strdup("Empty");
    switch (v->vt & ~VT_ARRAY & ~VT_BYREF) {
        case VT_EMPTY: return _strdup("Empty");
        case VT_NULL: return _strdup("Null");
        case VT_I2: return _strdup("Integer");
        case VT_I4: return _strdup("Long");
        case VT_R4: return _strdup("Single");
        case VT_R8: return _strdup("Double");
        case VT_CY: return _strdup("Currency");
        case VT_DATE: return _strdup("Date");
        case VT_BSTR: return _strdup("String");
        case VT_DISPATCH:
        case VT_UNKNOWN: return _strdup("Object");
        case VT_BOOL: return _strdup("Boolean");
        case VT_UI1: return _strdup("Byte");
        case VT_I8: return _strdup("LongLong");
        default: return _strdup("Variant");
    }
}

short vb6_variant_is_empty(const Vb6Variant* v) {
    return (!v || v->vt == VT_EMPTY) ? -1 : 0;
}

short vb6_variant_is_null(const Vb6Variant* v) {
    return (v && v->vt == VT_NULL) ? -1 : 0;
}

short vb6_variant_is_numeric(const Vb6Variant* v) {
    if (!v) return 0;
    switch (v->vt) {
        case VT_UI1:
        case VT_I2:
        case VT_I4:
        case VT_I8:
        case VT_R4:
        case VT_R8:
        case VT_CY:
        case VT_BOOL:
            return -1;
        case VT_BSTR: {
            if (!v->data.strVal || !*v->data.strVal) return 0;
            char* end;
            strtod(v->data.strVal, &end);
            while (*end && isspace((unsigned char)*end)) end++;
            return (*end == '\0') ? -1 : 0;
        }
        default:
            return 0;
    }
}

short vb6_variant_is_date(const Vb6Variant* v) {
    return (v && v->vt == VT_DATE) ? -1 : 0;
}

short vb6_variant_is_array(const Vb6Variant* v) {
    return (v && (v->vt & VT_ARRAY) != 0) ? -1 : 0;
}

void vb6_variant_add(Vb6Variant* res, const Vb6Variant* l, const Vb6Variant* r) {
    if (!res) return;
    if (l && r && l->vt == VT_BSTR && r->vt == VT_BSTR) {
        char* joined = vb6_string_concat(l->data.strVal, r->data.strVal);
        vb6_variant_from_str(res, joined);
        if (joined) free(joined);
        return;
    }
    if ((l && (l->vt == VT_R8 || l->vt == VT_R4)) || (r && (r->vt == VT_R8 || r->vt == VT_R4))) {
        double d = vb6_variant_to_f64(l) + vb6_variant_to_f64(r);
        vb6_variant_from_f64(res, d);
    } else if ((l && l->vt == VT_I8) || (r && r->vt == VT_I8)) {
        long long ll = vb6_variant_to_i64(l) + vb6_variant_to_i64(r);
        vb6_variant_from_i64(res, ll);
    } else {
        int i = vb6_variant_to_i32(l) + vb6_variant_to_i32(r);
        vb6_variant_from_i32(res, i);
    }
}

void vb6_variant_sub(Vb6Variant* res, const Vb6Variant* l, const Vb6Variant* r) {
    if (!res) return;
    if ((l && (l->vt == VT_R8 || l->vt == VT_R4)) || (r && (r->vt == VT_R8 || r->vt == VT_R4))) {
        vb6_variant_from_f64(res, vb6_variant_to_f64(l) - vb6_variant_to_f64(r));
    } else {
        vb6_variant_from_i32(res, vb6_variant_to_i32(l) - vb6_variant_to_i32(r));
    }
}

void vb6_variant_mul(Vb6Variant* res, const Vb6Variant* l, const Vb6Variant* r) {
    if (!res) return;
    if ((l && (l->vt == VT_R8 || l->vt == VT_R4)) || (r && (r->vt == VT_R8 || r->vt == VT_R4))) {
        vb6_variant_from_f64(res, vb6_variant_to_f64(l) * vb6_variant_to_f64(r));
    } else {
        vb6_variant_from_i32(res, vb6_variant_to_i32(l) * vb6_variant_to_i32(r));
    }
}

void vb6_variant_div(Vb6Variant* res, const Vb6Variant* l, const Vb6Variant* r) {
    if (!res) return;
    double den = vb6_variant_to_f64(r);
    vb6_variant_from_f64(res, den != 0.0 ? (vb6_variant_to_f64(l) / den) : 0.0);
}

void vb6_variant_int_div(Vb6Variant* res, const Vb6Variant* l, const Vb6Variant* r) {
    if (!res) return;
    int den = vb6_variant_to_i32(r);
    vb6_variant_from_i32(res, den != 0 ? (vb6_variant_to_i32(l) / den) : 0);
}

void vb6_variant_mod(Vb6Variant* res, const Vb6Variant* l, const Vb6Variant* r) {
    if (!res) return;
    int den = vb6_variant_to_i32(r);
    vb6_variant_from_i32(res, den != 0 ? (vb6_variant_to_i32(l) % den) : 0);
}

void vb6_variant_concat(Vb6Variant* res, const Vb6Variant* l, const Vb6Variant* r) {
    if (!res) return;
    char* s1 = vb6_variant_to_str(l);
    char* s2 = vb6_variant_to_str(r);
    char* joined = vb6_string_concat(s1, s2);
    vb6_variant_from_str(res, joined);
    if (s1) free(s1);
    if (s2) free(s2);
    if (joined) free(joined);
}

void vb6_variant_neg(Vb6Variant* res, const Vb6Variant* v) {
    if (!res) return;
    if (v && (v->vt == VT_R8 || v->vt == VT_R4)) {
        vb6_variant_from_f64(res, -vb6_variant_to_f64(v));
    } else {
        vb6_variant_from_i32(res, -vb6_variant_to_i32(v));
    }
}

void vb6_variant_not(Vb6Variant* res, const Vb6Variant* v) {
    if (!res) return;
    int val = vb6_variant_to_i32(v);
    vb6_variant_from_i32(res, ~val);
}

void vb6_variant_and(Vb6Variant* res, const Vb6Variant* l, const Vb6Variant* r) {
    if (!res) return;
    vb6_variant_from_i32(res, vb6_variant_to_i32(l) & vb6_variant_to_i32(r));
}

void vb6_variant_or(Vb6Variant* res, const Vb6Variant* l, const Vb6Variant* r) {
    if (!res) return;
    vb6_variant_from_i32(res, vb6_variant_to_i32(l) | vb6_variant_to_i32(r));
}

void vb6_variant_xor(Vb6Variant* res, const Vb6Variant* l, const Vb6Variant* r) {
    if (!res) return;
    vb6_variant_from_i32(res, vb6_variant_to_i32(l) ^ vb6_variant_to_i32(r));
}

int vb6_variant_compare(const Vb6Variant* l, const Vb6Variant* r) {
    if (!l && !r) return 0;
    if (!l) return -1;
    if (!r) return 1;
    if (l->vt == VT_BSTR && r->vt == VT_BSTR) {
        return strcmp(l->data.strVal ? l->data.strVal : "", r->data.strVal ? r->data.strVal : "");
    }
    double dl = vb6_variant_to_f64(l);
    double dr = vb6_variant_to_f64(r);
    return (dl < dr) ? -1 : (dl > dr ? 1 : 0);
}

short vb6_variant_equal(const Vb6Variant* l, const Vb6Variant* r) {
    return (vb6_variant_compare(l, r) == 0) ? -1 : 0;
}

void vb6_debug_print_variant(const Vb6Variant* v) {
    char* s = vb6_variant_to_str(v);
    vb6_debug_print(s);
    if (s) free(s);
}

// Memory and UDT helpers
void vb6_memory_copy(void* dest, const void* src, uint64_t size) {
    if (!dest || !src || size == 0) return;
    memcpy(dest, src, (size_t)size);
}

void vb6_memory_zero(void* dest, uint64_t size) {
    if (!dest || size == 0) return;
    memset(dest, 0, (size_t)size);
}

void vb6_fixed_str_set(char* dest, uint64_t fixed_len_u64, const char* src) {
    size_t fixed_len = (size_t)fixed_len_u64;
    if (!dest || fixed_len == 0) return;
    size_t src_len = src ? strlen(src) : 0;
    if (src_len >= fixed_len) {
        memcpy(dest, src, fixed_len);
    } else {
        if (src_len > 0) {
            memcpy(dest, src, src_len);
        }
        memset(dest + src_len, ' ', fixed_len - src_len);
    }
}

char* vb6_fixed_str_get(const char* src, uint64_t fixed_len_u64) {
    size_t fixed_len = (size_t)fixed_len_u64;
    char* res = (char*)malloc(fixed_len + 1);
    if (!res) return NULL;
    if (src && fixed_len > 0) {
        memcpy(res, src, fixed_len);
    } else {
        memset(res, ' ', fixed_len);
    }
    res[fixed_len] = '\0';
    return res;
}

// -------------------------------------------------------------
// VB6 Class / Object Runtime Subsystem
// -------------------------------------------------------------

typedef struct {
    int64_t ref_count;
    void (*terminate_fn)(void*);
} Vb6ObjectHeader;

void* vb6_object_create(uint64_t size_u64, void (*terminate_fn)(void*)) {
    size_t size = (size_t)size_u64;
    size_t total = sizeof(Vb6ObjectHeader) + size;
    Vb6ObjectHeader* header = (Vb6ObjectHeader*)malloc(total);
    if (!header) return NULL;
    header->ref_count = 1;
    header->terminate_fn = terminate_fn;
    void* obj_ptr = (void*)(header + 1);
    memset(obj_ptr, 0, size);
    return obj_ptr;
}

void vb6_object_addref(void* obj) {
    if (!obj) return;
    Vb6ObjectHeader* header = ((Vb6ObjectHeader*)obj) - 1;
    header->ref_count++;
}

void vb6_object_release(void* obj) {
    if (!obj) return;
    Vb6ObjectHeader* header = ((Vb6ObjectHeader*)obj) - 1;
    header->ref_count--;
    if (header->ref_count <= 0) {
        if (header->terminate_fn) {
            header->terminate_fn(obj);
        }
        free(header);
    }
}

int64_t vb6_object_get_refcount(void* obj) {
    if (!obj) return 0;
    Vb6ObjectHeader* header = ((Vb6ObjectHeader*)obj) - 1;
    return header->ref_count;
}

// -------------------------------------------------------------
// VB6 Win32 UI and Controls Subsystem
// -------------------------------------------------------------

#define VB6_EVENT_CLICK   1
#define VB6_EVENT_CHANGE  2
#define VB6_EVENT_LOAD    3
#define VB6_EVENT_UNLOAD  4
#define VB6_EVENT_TIMER   5

typedef void (*Vb6EventCallback)(void* target);

typedef struct {
    void* handle; // HWND or timer_id
    int event_type;
    Vb6EventCallback callback;
    void* target; // object pointer (this)
} Vb6EventHandler;

#define MAX_EVENT_HANDLERS 1024
static Vb6EventHandler s_handlers[MAX_EVENT_HANDLERS];
static int s_handler_count = 0;

void vb6_register_event_handler(void* handle, int event_type, Vb6EventCallback cb, void* target) {
    if (!handle || !cb) return;
    for (int i = 0; i < s_handler_count; i++) {
        if (s_handlers[i].handle == handle && s_handlers[i].event_type == event_type) {
            s_handlers[i].callback = cb;
            s_handlers[i].target = target;
            return;
        }
    }
    if (s_handler_count < MAX_EVENT_HANDLERS) {
        s_handlers[s_handler_count].handle = handle;
        s_handlers[s_handler_count].event_type = event_type;
        s_handlers[s_handler_count].callback = cb;
        s_handlers[s_handler_count].target = target;
        s_handler_count++;
    }
}

void vb6_trigger_event(void* handle, int event_type) {
    for (int i = 0; i < s_handler_count; i++) {
        if (s_handlers[i].handle == handle && s_handlers[i].event_type == event_type) {
            if (s_handlers[i].callback) {
                s_handlers[i].callback(s_handlers[i].target);
            }
        }
    }
}

int vb6_do_events(void) {
    MSG msg;
    int count = 0;
    while (PeekMessageA(&msg, NULL, 0, 0, PM_REMOVE)) {
        TranslateMessage(&msg);
        DispatchMessageA(&msg);
        count++;
    }
    return count;
}

static LRESULT CALLBACK Vb6FormWndProc(HWND hwnd, UINT uMsg, WPARAM wParam, LPARAM lParam) {
    switch (uMsg) {
        case WM_COMMAND: {
            HWND child = (HWND)lParam;
            WORD notify_code = HIWORD(wParam);
            if (child) {
                char cls_name[32];
                cls_name[0] = '\0';
                GetClassNameA(child, cls_name, sizeof(cls_name));
                if (_stricmp(cls_name, "LISTBOX") == 0) {
                    if (notify_code == LBN_SELCHANGE) {
                        vb6_trigger_event((void*)child, VB6_EVENT_CLICK);
                    }
                } else if (_stricmp(cls_name, "COMBOBOX") == 0) {
                    if (notify_code == CBN_SELCHANGE) {
                        vb6_trigger_event((void*)child, VB6_EVENT_CLICK);
                    } else if (notify_code == CBN_EDITCHANGE) {
                        vb6_trigger_event((void*)child, VB6_EVENT_CHANGE);
                    }
                } else if (notify_code == BN_CLICKED) {
                    vb6_trigger_event((void*)child, VB6_EVENT_CLICK);
                } else if (notify_code == EN_CHANGE) {
                    vb6_trigger_event((void*)child, VB6_EVENT_CHANGE);
                }
            } else if (notify_code == 0) {
                WORD menu_id = LOWORD(wParam);
                vb6_trigger_event((void*)(intptr_t)menu_id, VB6_EVENT_CLICK);
            }
            break;
        }
        case WM_HSCROLL:
        case WM_VSCROLL: {
            HWND sb = (HWND)lParam;
            if (sb) {
                int min_pos = 0, max_pos = 100;
                GetScrollRange(sb, SB_CTL, &min_pos, &max_pos);
                int pos = GetScrollPos(sb, SB_CTL);
                switch (LOWORD(wParam)) {
                    case SB_LINELEFT:  pos -= 1; break;
                    case SB_LINERIGHT: pos += 1; break;
                    case SB_PAGELEFT:  pos -= 10; break;
                    case SB_PAGERIGHT: pos += 10; break;
                    case SB_THUMBPOSITION:
                    case SB_THUMBTRACK:
                        pos = (int)(short)HIWORD(wParam);
                        break;
                    default: break;
                }
                if (pos < min_pos) pos = min_pos;
                if (pos > max_pos) pos = max_pos;
                SetScrollPos(sb, SB_CTL, pos, TRUE);
                vb6_trigger_event((void*)sb, VB6_EVENT_CHANGE);
            }
            break;
        }
        case WM_TIMER: {
            UINT_PTR timer_id = (UINT_PTR)wParam;
            vb6_trigger_event((void*)timer_id, VB6_EVENT_TIMER);
            break;
        }
        case WM_CLOSE: {
            vb6_trigger_event((void*)hwnd, VB6_EVENT_UNLOAD);
            DestroyWindow(hwnd);
            return 0;
        }
        default:
            break;
    }
    return DefWindowProcA(hwnd, uMsg, wParam, lParam);
}

static void EnsureVb6WindowClass(void) {
    static int s_registered = 0;
    if (s_registered) return;
    s_registered = 1;

    WNDCLASSEXA wc;
    memset(&wc, 0, sizeof(wc));
    wc.cbSize = sizeof(WNDCLASSEXA);
    wc.style = CS_HREDRAW | CS_VREDRAW;
    wc.lpfnWndProc = Vb6FormWndProc;
    wc.hInstance = GetModuleHandleA(NULL);
    wc.hCursor = LoadCursorA(NULL, IDC_ARROW);
    wc.hbrBackground = (HBRUSH)(COLOR_BTNFACE + 1);
    wc.lpszClassName = "VB6_Form_Class";
    RegisterClassExA(&wc);
}

void* vb6_form_create(const char* caption, int left, int top, int width, int height) {
    EnsureVb6WindowClass();
    int x = (left > 500) ? (left / 15) : left;
    int y = (top > 500) ? (top / 15) : top;
    int w = (width > 500) ? (width / 15) : (width > 0 ? width : 400);
    int h = (height > 500) ? (height / 15) : (height > 0 ? height : 300);
    if (x <= 0) x = CW_USEDEFAULT;
    if (y <= 0) y = CW_USEDEFAULT;

    HWND hwnd = CreateWindowExA(
        0,
        "VB6_Form_Class",
        caption ? caption : "Form",
        WS_OVERLAPPEDWINDOW,
        x, y, w, h,
        NULL,
        NULL,
        GetModuleHandleA(NULL),
        NULL
    );
    return (void*)hwnd;
}

void vb6_form_show(void* hwnd, int modal) {
    if (hwnd) {
        ShowWindow((HWND)hwnd, SW_SHOW);
        UpdateWindow((HWND)hwnd);
        vb6_trigger_event(hwnd, VB6_EVENT_LOAD);
        vb6_do_events();
    }
}

void vb6_form_hide(void* hwnd) {
    if (hwnd) {
        ShowWindow((HWND)hwnd, SW_HIDE);
    }
}

void vb6_form_close(void* hwnd) {
    if (hwnd) {
        vb6_trigger_event(hwnd, VB6_EVENT_UNLOAD);
        DestroyWindow((HWND)hwnd);
    }
}

void* vb6_control_create_button(void* parent, const char* caption, int left, int top, int width, int height) {
    int x = (left > 500) ? (left / 15) : left;
    int y = (top > 500) ? (top / 15) : top;
    int w = (width > 500) ? (width / 15) : (width > 0 ? width : 100);
    int h = (height > 500) ? (height / 15) : (height > 0 ? height : 30);
    static int s_btn_id = 1000;
    HWND hwnd = CreateWindowExA(
        0,
        "BUTTON",
        caption ? caption : "",
        WS_CHILD | WS_VISIBLE | BS_PUSHBUTTON,
        x, y, w, h,
        (HWND)parent,
        (HMENU)(intptr_t)(s_btn_id++),
        GetModuleHandleA(NULL),
        NULL
    );
    return (void*)hwnd;
}

void* vb6_control_create_textbox(void* parent, const char* text, int left, int top, int width, int height, int multiline) {
    int x = (left > 500) ? (left / 15) : left;
    int y = (top > 500) ? (top / 15) : top;
    int w = (width > 500) ? (width / 15) : (width > 0 ? width : 120);
    int h = (height > 500) ? (height / 15) : (height > 0 ? height : 25);
    static int s_txt_id = 2000;
    DWORD style = WS_CHILD | WS_VISIBLE | WS_BORDER | (multiline ? (ES_MULTILINE | ES_AUTOVSCROLL) : ES_AUTOHSCROLL);
    HWND hwnd = CreateWindowExA(
        WS_EX_CLIENTEDGE,
        "EDIT",
        text ? text : "",
        style,
        x, y, w, h,
        (HWND)parent,
        (HMENU)(intptr_t)(s_txt_id++),
        GetModuleHandleA(NULL),
        NULL
    );
    return (void*)hwnd;
}

void* vb6_control_create_label(void* parent, const char* caption, int left, int top, int width, int height) {
    int x = (left > 500) ? (left / 15) : left;
    int y = (top > 500) ? (top / 15) : top;
    int w = (width > 500) ? (width / 15) : (width > 0 ? width : 100);
    int h = (height > 500) ? (height / 15) : (height > 0 ? height : 20);
    static int s_lbl_id = 3000;
    HWND hwnd = CreateWindowExA(
        0,
        "STATIC",
        caption ? caption : "",
        WS_CHILD | WS_VISIBLE,
        x, y, w, h,
        (HWND)parent,
        (HMENU)(intptr_t)(s_lbl_id++),
        GetModuleHandleA(NULL),
        NULL
    );
    return (void*)hwnd;
}

void* vb6_control_create_checkbox(void* parent, const char* caption, int left, int top, int width, int height) {
    int x = (left > 500) ? (left / 15) : left;
    int y = (top > 500) ? (top / 15) : top;
    int w = (width > 500) ? (width / 15) : (width > 0 ? width : 100);
    int h = (height > 500) ? (height / 15) : (height > 0 ? height : 25);
    static int s_chk_id = 4000;
    HWND hwnd = CreateWindowExA(
        0,
        "BUTTON",
        caption ? caption : "",
        WS_CHILD | WS_VISIBLE | BS_AUTOCHECKBOX,
        x, y, w, h,
        (HWND)parent,
        (HMENU)(intptr_t)(s_chk_id++),
        GetModuleHandleA(NULL),
        NULL
    );
    return (void*)hwnd;
}

void* vb6_control_create_option(void* parent, const char* caption, int left, int top, int width, int height) {
    int x = (left > 500) ? (left / 15) : left;
    int y = (top > 500) ? (top / 15) : top;
    int w = (width > 500) ? (width / 15) : (width > 0 ? width : 100);
    int h = (height > 500) ? (height / 15) : (height > 0 ? height : 25);
    static int s_opt_id = 5000;
    HWND hwnd = CreateWindowExA(
        0,
        "BUTTON",
        caption ? caption : "",
        WS_CHILD | WS_VISIBLE | BS_AUTORADIOBUTTON,
        x, y, w, h,
        (HWND)parent,
        (HMENU)(intptr_t)(s_opt_id++),
        GetModuleHandleA(NULL),
        NULL
    );
    return (void*)hwnd;
}

void* vb6_control_create_frame(void* parent, const char* caption, int left, int top, int width, int height) {
    int x = (left > 500) ? (left / 15) : left;
    int y = (top > 500) ? (top / 15) : top;
    int w = (width > 500) ? (width / 15) : (width > 0 ? width : 200);
    int h = (height > 500) ? (height / 15) : (height > 0 ? height : 150);
    static int s_frm_id = 6000;
    HWND hwnd = CreateWindowExA(
        0,
        "BUTTON",
        caption ? caption : "",
        WS_CHILD | WS_VISIBLE | BS_GROUPBOX,
        x, y, w, h,
        (HWND)parent,
        (HMENU)(intptr_t)(s_frm_id++),
        GetModuleHandleA(NULL),
        NULL
    );
    return (void*)hwnd;
}

void* vb6_control_create_timer(void* parent, int interval, int enabled) {
    static int s_timer_id = 7000;
    UINT_PTR id = (UINT_PTR)(s_timer_id++);
    if (enabled && interval > 0 && parent) {
        SetTimer((HWND)parent, id, (UINT)interval, NULL);
    }
    return (void*)id;
}

void vb6_control_set_text(void* hwnd, const char* text) {
    if (hwnd) {
        SetWindowTextA((HWND)hwnd, text ? text : "");
    }
}

char* vb6_control_get_text(void* hwnd) {
    if (!hwnd) return _strdup("");
    int len = GetWindowTextLengthA((HWND)hwnd);
    char* buf = (char*)malloc(len + 1);
    if (!buf) return _strdup("");
    GetWindowTextA((HWND)hwnd, buf, len + 1);
    return buf;
}

void vb6_control_set_value(void* hwnd, int value) {
    if (hwnd) {
        SendMessageA((HWND)hwnd, BM_SETCHECK, (WPARAM)value, 0);
    }
}

int vb6_control_get_value(void* hwnd) {
    if (!hwnd) return 0;
    return (int)SendMessageA((HWND)hwnd, BM_GETCHECK, 0, 0);
}

void vb6_control_set_bounds(void* hwnd, int left, int top, int width, int height) {
    if (hwnd) {
        int x = (left > 500) ? (left / 15) : left;
        int y = (top > 500) ? (top / 15) : top;
        int w = (width > 500) ? (width / 15) : width;
        int h = (height > 500) ? (height / 15) : height;
        SetWindowPos((HWND)hwnd, NULL, x, y, w, h, SWP_NOZORDER | SWP_NOACTIVATE);
    }
}

void vb6_control_set_visible(void* hwnd, int visible) {
    if (hwnd) {
        ShowWindow((HWND)hwnd, visible ? SW_SHOW : SW_HIDE);
    }
}

void vb6_control_set_enabled(void* hwnd, int enabled) {
    if (hwnd) {
        EnableWindow((HWND)hwnd, enabled ? TRUE : FALSE);
    }
}

void vb6_control_trigger_click(void* hwnd) {
    if (hwnd) {
        SendMessageA((HWND)hwnd, BM_CLICK, 0, 0);
        vb6_do_events();
    }
}

// ============================================================================
// Hito 20: Array Flat Iteration, VBA.Collection, PropertyBag & Event Sink
// ============================================================================

int32_t vb6_array_total_count(void* arr_ptr) {
    Vb6Array* arr = (Vb6Array*)arr_ptr;
    if (!arr || !arr->data || arr->dims <= 0) return 0;
    int32_t total = 1;
    for (int i = 0; i < arr->dims; i++) {
        total *= arr->bounds[i].count;
    }
    return total;
}

void* vb6_array_flat_elem_ptr(void* arr_ptr, int32_t flat_idx) {
    Vb6Array* arr = (Vb6Array*)arr_ptr;
    if (!arr || !arr->data || flat_idx < 0) return NULL;
    return (char*)arr->data + ((size_t)flat_idx * (size_t)arr->elem_size);
}

void vb6_variant_from_obj(Vb6Variant* v, void* obj) {
    if (!v) return;
    vb6_variant_clear(v);
    v->vt = 9; // VT_DISPATCH
    v->data.pObj = obj;
}

void* vb6_variant_to_obj(const Vb6Variant* v) {
    if (!v) return NULL;
    if (v->vt == 9 || v->vt == 13) { // VT_DISPATCH or VT_UNKNOWN
        return v->data.pObj;
    }
    return NULL;
}

// --- VBA.Collection ---
typedef struct {
    Vb6Variant value;
    char* key; // NULL if unkeyed
} Vb6CollectionEntry;

typedef struct {
    Vb6CollectionEntry* entries;
    int32_t count;
    int32_t capacity;
} Vb6Collection;

static void vb6_collection_destroy_cb(void* obj_ptr) {
    Vb6Collection* col = (Vb6Collection*)obj_ptr;
    if (!col) return;
    for (int32_t i = 0; i < col->count; i++) {
        vb6_variant_clear(&col->entries[i].value);
        if (col->entries[i].key) free(col->entries[i].key);
    }
    if (col->entries) free(col->entries);
    col->entries = NULL;
    col->count = 0;
    col->capacity = 0;
}

void* vb6_collection_create(void) {
    Vb6Collection* col = (Vb6Collection*)vb6_object_create(sizeof(Vb6Collection), vb6_collection_destroy_cb);
    if (!col) return NULL;
    col->entries = NULL;
    col->count = 0;
    col->capacity = 0;
    return col;
}

static int32_t vb6_collection_find_key(Vb6Collection* col, const char* key) {
    if (!col || !key || !key[0]) return -1;
    for (int32_t i = 0; i < col->count; i++) {
        if (col->entries[i].key && _stricmp(col->entries[i].key, key) == 0) {
            return i;
        }
    }
    return -1;
}

static int32_t vb6_collection_resolve_index(Vb6Collection* col, const Vb6Variant* index) {
    if (!col || !index) return -1;
    if (index->vt == VT_BSTR && index->data.strVal) {
        return vb6_collection_find_key(col, index->data.strVal);
    }
    int32_t idx1 = vb6_variant_to_i32(index);
    if (idx1 >= 1 && idx1 <= col->count) {
        return idx1 - 1;
    }
    return -1;
}

void vb6_collection_add(void* col_ptr, const Vb6Variant* item, const char* key, const Vb6Variant* before, const Vb6Variant* after) {
    Vb6Collection* col = (Vb6Collection*)col_ptr;
    if (!col || !item) return;

    if (key && key[0] && vb6_collection_find_key(col, key) >= 0) {
        vb6_err_raise(457, "Collection", "This key is already associated with an element of this collection", NULL, 0);
        return;
    }

    int32_t insert_pos = col->count;
    if (before && before->vt != VT_EMPTY && before->vt != 10 /* VT_ERROR */) {
        int32_t b_idx = vb6_collection_resolve_index(col, before);
        if (b_idx < 0) {
            vb6_err_raise(5, "Collection", "Invalid procedure call or argument", NULL, 0);
            return;
        }
        insert_pos = b_idx;
    } else if (after && after->vt != VT_EMPTY && after->vt != 10) {
        int32_t a_idx = vb6_collection_resolve_index(col, after);
        if (a_idx < 0) {
            vb6_err_raise(5, "Collection", "Invalid procedure call or argument", NULL, 0);
            return;
        }
        insert_pos = a_idx + 1;
    }

    if (col->count >= col->capacity) {
        int32_t new_cap = col->capacity == 0 ? 8 : col->capacity * 2;
        Vb6CollectionEntry* next = (Vb6CollectionEntry*)realloc(col->entries, (size_t)new_cap * sizeof(Vb6CollectionEntry));
        if (!next) return;
        col->entries = next;
        col->capacity = new_cap;
    }

    for (int32_t i = col->count; i > insert_pos; i--) {
        col->entries[i] = col->entries[i - 1];
    }

    vb6_variant_init(&col->entries[insert_pos].value);
    vb6_variant_copy(&col->entries[insert_pos].value, item);
    col->entries[insert_pos].key = (key && key[0]) ? _strdup(key) : NULL;
    col->count++;
}

void vb6_collection_item(void* col_ptr, const Vb6Variant* index, Vb6Variant* out_val) {
    if (!out_val) return;
    vb6_variant_init(out_val);
    Vb6Collection* col = (Vb6Collection*)col_ptr;
    int32_t idx = vb6_collection_resolve_index(col, index);
    if (idx < 0) {
        vb6_err_raise(5, "Collection", "Invalid procedure call or argument", NULL, 0);
        return;
    }
    vb6_variant_copy(out_val, &col->entries[idx].value);
}

void vb6_collection_item_by_pos(void* col_ptr, int32_t zero_based_idx, Vb6Variant* out_val) {
    if (!out_val) return;
    vb6_variant_init(out_val);
    Vb6Collection* col = (Vb6Collection*)col_ptr;
    if (!col || zero_based_idx < 0 || zero_based_idx >= col->count) return;
    vb6_variant_copy(out_val, &col->entries[zero_based_idx].value);
}

int32_t vb6_collection_count(void* col_ptr) {
    Vb6Collection* col = (Vb6Collection*)col_ptr;
    return col ? col->count : 0;
}

void vb6_collection_remove(void* col_ptr, const Vb6Variant* index) {
    Vb6Collection* col = (Vb6Collection*)col_ptr;
    int32_t idx = vb6_collection_resolve_index(col, index);
    if (idx < 0) {
        vb6_err_raise(5, "Collection", "Invalid procedure call or argument", NULL, 0);
        return;
    }
    vb6_variant_clear(&col->entries[idx].value);
    if (col->entries[idx].key) free(col->entries[idx].key);
    for (int32_t i = idx; i < col->count - 1; i++) {
        col->entries[i] = col->entries[i + 1];
    }
    col->count--;
}

// --- VBRUN.PropertyBag ---
typedef struct {
    char* name;
    Vb6Variant value;
} Vb6PropBagEntry;

typedef struct {
    Vb6PropBagEntry* entries;
    int32_t count;
    int32_t capacity;
} Vb6PropertyBag;

static void vb6_propbag_destroy_cb(void* obj_ptr) {
    Vb6PropertyBag* pb = (Vb6PropertyBag*)obj_ptr;
    if (!pb) return;
    for (int32_t i = 0; i < pb->count; i++) {
        if (pb->entries[i].name) free(pb->entries[i].name);
        vb6_variant_clear(&pb->entries[i].value);
    }
    if (pb->entries) free(pb->entries);
}

void* vb6_propbag_create(void) {
    Vb6PropertyBag* pb = (Vb6PropertyBag*)vb6_object_create(sizeof(Vb6PropertyBag), vb6_propbag_destroy_cb);
    if (!pb) return NULL;
    pb->entries = NULL;
    pb->count = 0;
    pb->capacity = 0;
    return pb;
}

void vb6_propbag_write(void* pb_ptr, const char* name, const Vb6Variant* value) {
    Vb6PropertyBag* pb = (Vb6PropertyBag*)pb_ptr;
    if (!pb || !name || !value) return;
    for (int32_t i = 0; i < pb->count; i++) {
        if (_stricmp(pb->entries[i].name, name) == 0) {
            vb6_variant_copy(&pb->entries[i].value, value);
            return;
        }
    }
    if (pb->count >= pb->capacity) {
        int32_t new_cap = pb->capacity == 0 ? 8 : pb->capacity * 2;
        Vb6PropBagEntry* next = (Vb6PropBagEntry*)realloc(pb->entries, (size_t)new_cap * sizeof(Vb6PropBagEntry));
        if (!next) return;
        pb->entries = next;
        pb->capacity = new_cap;
    }
    pb->entries[pb->count].name = _strdup(name);
    vb6_variant_init(&pb->entries[pb->count].value);
    vb6_variant_copy(&pb->entries[pb->count].value, value);
    pb->count++;
}

void vb6_propbag_read(void* pb_ptr, const char* name, const Vb6Variant* default_val, Vb6Variant* out_val) {
    if (!out_val) return;
    vb6_variant_init(out_val);
    Vb6PropertyBag* pb = (Vb6PropertyBag*)pb_ptr;
    if (pb && name) {
        for (int32_t i = 0; i < pb->count; i++) {
            if (_stricmp(pb->entries[i].name, name) == 0) {
                vb6_variant_copy(out_val, &pb->entries[i].value);
                return;
            }
        }
    }
    if (default_val) {
        vb6_variant_copy(out_val, default_val);
    }
}

// --- Custom Class Event Sink (Event / RaiseEvent / WithEvents) ---
typedef struct {
    void* sender;
    char event_name[128];
    void* receiver;
    void* callback_fn;
} Vb6ClassEventSub;

#define MAX_CLASS_EVENT_SUBS 512
static Vb6ClassEventSub s_class_event_subs[MAX_CLASS_EVENT_SUBS];
static int s_class_event_sub_count = 0;

void vb6_event_subscribe(void* sender, const char* event_name, void* receiver, void* callback_fn) {
    if (!sender || !event_name) return;
    for (int i = 0; i < s_class_event_sub_count; i++) {
        if (s_class_event_subs[i].sender == sender && _stricmp(s_class_event_subs[i].event_name, event_name) == 0) {
            s_class_event_subs[i].receiver = receiver;
            s_class_event_subs[i].callback_fn = callback_fn;
            return;
        }
    }
    if (s_class_event_sub_count < MAX_CLASS_EVENT_SUBS && callback_fn) {
        s_class_event_subs[s_class_event_sub_count].sender = sender;
        strncpy_s(s_class_event_subs[s_class_event_sub_count].event_name, 128, event_name, _TRUNCATE);
        s_class_event_subs[s_class_event_sub_count].receiver = receiver;
        s_class_event_subs[s_class_event_sub_count].callback_fn = callback_fn;
        s_class_event_sub_count++;
    }
}

void* vb6_event_get_handler(void* sender, const char* event_name, void** out_receiver) {
    if (out_receiver) *out_receiver = NULL;
    if (!sender || !event_name) return NULL;
    for (int i = 0; i < s_class_event_sub_count; i++) {
        if (s_class_event_subs[i].sender == sender && _stricmp(s_class_event_subs[i].event_name, event_name) == 0) {
            if (out_receiver) *out_receiver = s_class_event_subs[i].receiver;
            return s_class_event_subs[i].callback_fn;
        }
    }
    return NULL;
}




// ============================================================================
// Hito 21: Classic File I/O, Expanded Controls/Menus, and VBA Standard Library
// ============================================================================

#define VB6_MAX_FILES 512
#define VB6_FMODE_NONE   0
#define VB6_FMODE_INPUT  1
#define VB6_FMODE_OUTPUT 2
#define VB6_FMODE_APPEND 3
#define VB6_FMODE_BINARY 4
#define VB6_FMODE_RANDOM 5

typedef struct {
    FILE* fp;
    int32_t mode;
    int32_t rec_len;
    int32_t col_pos;
} Vb6FileSlot;

static Vb6FileSlot s_files[VB6_MAX_FILES + 1];

static Vb6FileSlot* vb6_get_open_file(int32_t file_num) {
    if (file_num < 1 || file_num > VB6_MAX_FILES || !s_files[file_num].fp) {
        vb6_err_raise(52, "VBA", "Bad file name or number", NULL, 0);
        return NULL;
    }
    return &s_files[file_num];
}

int32_t vb6_file_freefile(int32_t range_num) {
    int32_t start = (range_num == 1) ? 256 : 1;
    int32_t end = (range_num == 1) ? 512 : 255;
    for (int32_t i = start; i <= end; i++) {
        if (!s_files[i].fp) {
            return i;
        }
    }
    vb6_err_raise(67, "VBA", "Too many files", NULL, 0);
    return 0;
}

void vb6_file_open(const char* path, int32_t mode, int32_t file_num, int32_t rec_len) {
    if (!path || path[0] == '\0' || file_num < 1 || file_num > VB6_MAX_FILES) {
        vb6_err_raise(52, "VBA", "Bad file name or number", NULL, 0);
        return;
    }
    if (s_files[file_num].fp) {
        vb6_err_raise(55, "VBA", "File already open", NULL, 0);
        return;
    }
    FILE* fp = NULL;
    switch (mode) {
        case VB6_FMODE_INPUT:
            fopen_s(&fp, path, "rb");
            if (!fp) {
                vb6_err_raise(53, "VBA", "File not found", NULL, 0);
                return;
            }
            break;
        case VB6_FMODE_OUTPUT:
            fopen_s(&fp, path, "wb");
            break;
        case VB6_FMODE_APPEND:
            fopen_s(&fp, path, "ab");
            break;
        case VB6_FMODE_BINARY:
        case VB6_FMODE_RANDOM:
            fopen_s(&fp, path, "r+b");
            if (!fp) {
                fopen_s(&fp, path, "w+b");
            }
            break;
        default:
            vb6_err_raise(54, "VBA", "Bad file mode", NULL, 0);
            return;
    }
    if (!fp) {
        vb6_err_raise(75, "VBA", "Path/File access error", NULL, 0);
        return;
    }
    s_files[file_num].fp = fp;
    s_files[file_num].mode = mode;
    s_files[file_num].rec_len = (rec_len > 0) ? rec_len : 128;
    s_files[file_num].col_pos = 0;
}

void vb6_file_close(int32_t file_num) {
    if (file_num == 0) {
        for (int32_t i = 1; i <= VB6_MAX_FILES; i++) {
            if (s_files[i].fp) {
                fclose(s_files[i].fp);
                s_files[i].fp = NULL;
                s_files[i].mode = VB6_FMODE_NONE;
                s_files[i].col_pos = 0;
            }
        }
        return;
    }
    if (file_num >= 1 && file_num <= VB6_MAX_FILES && s_files[file_num].fp) {
        fclose(s_files[file_num].fp);
        s_files[file_num].fp = NULL;
        s_files[file_num].mode = VB6_FMODE_NONE;
        s_files[file_num].col_pos = 0;
    }
}

void vb6_file_print_str(int32_t file_num, const char* s) {
    Vb6FileSlot* slot = vb6_get_open_file(file_num);
    if (!slot) return;
    if (slot->mode != VB6_FMODE_OUTPUT && slot->mode != VB6_FMODE_APPEND) {
        vb6_err_raise(54, "VBA", "Bad file mode", NULL, 0);
        return;
    }
    if (s && s[0] != '\0') {
        size_t len = strlen(s);
        fwrite(s, 1, len, slot->fp);
        slot->col_pos += (int32_t)len;
    }
}

void vb6_file_print_tab(int32_t file_num) {
    Vb6FileSlot* slot = vb6_get_open_file(file_num);
    if (!slot) return;
    int32_t spaces = 14 - (slot->col_pos % 14);
    for (int32_t i = 0; i < spaces; i++) {
        fputc(' ', slot->fp);
    }
    slot->col_pos += spaces;
}

void vb6_file_print_newline(int32_t file_num) {
    Vb6FileSlot* slot = vb6_get_open_file(file_num);
    if (!slot) return;
    fwrite("\r\n", 1, 2, slot->fp);
    fflush(slot->fp);
    slot->col_pos = 0;
}

void vb6_file_write_field(int32_t file_num, const Vb6Variant* val, int32_t is_last) {
    Vb6FileSlot* slot = vb6_get_open_file(file_num);
    if (!slot || !val) return;
    if (slot->mode != VB6_FMODE_OUTPUT && slot->mode != VB6_FMODE_APPEND) {
        vb6_err_raise(54, "VBA", "Bad file mode", NULL, 0);
        return;
    }
    switch (val->vt) {
        case VT_EMPTY:
            break;
        case VT_NULL:
            fputs("#NULL#", slot->fp);
            break;
        case VT_BOOL:
            fputs(val->data.boolVal ? "#TRUE#" : "#FALSE#", slot->fp);
            break;
        case VT_BSTR: {
            fputc('"', slot->fp);
            const char* p = val->data.strVal ? val->data.strVal : "";
            while (*p) {
                if (*p == '"') fputc('"', slot->fp);
                fputc(*p, slot->fp);
                p++;
            }
            fputc('"', slot->fp);
            break;
        }
        default: {
            char* s = vb6_variant_to_str((Vb6Variant*)val);
            if (s) {
                fputs(s, slot->fp);
                free(s);
            }
            break;
        }
    }
    if (is_last) {
        fwrite("\r\n", 1, 2, slot->fp);
        fflush(slot->fp);
        slot->col_pos = 0;
    } else {
        fputc(',', slot->fp);
    }
}

int16_t vb6_file_eof(int32_t file_num) {
    Vb6FileSlot* slot = vb6_get_open_file(file_num);
    if (!slot) return -1;
    int ch = fgetc(slot->fp);
    if (ch == EOF) {
        return -1;
    }
    ungetc(ch, slot->fp);
    return 0;
}

int64_t vb6_file_lof(int32_t file_num) {
    Vb6FileSlot* slot = vb6_get_open_file(file_num);
    if (!slot) return 0;
    fflush(slot->fp);
    int64_t cur = _ftelli64(slot->fp);
    _fseeki64(slot->fp, 0, SEEK_END);
    int64_t end_pos = _ftelli64(slot->fp);
    _fseeki64(slot->fp, cur, SEEK_SET);
    return end_pos;
}

int64_t vb6_file_loc(int32_t file_num) {
    Vb6FileSlot* slot = vb6_get_open_file(file_num);
    if (!slot) return 0;
    int64_t cur = _ftelli64(slot->fp);
    if (slot->mode == VB6_FMODE_RANDOM) {
        return cur / slot->rec_len;
    } else if (slot->mode == VB6_FMODE_BINARY) {
        return cur;
    }
    return cur / 128;
}

int64_t vb6_file_seek_get(int32_t file_num) {
    Vb6FileSlot* slot = vb6_get_open_file(file_num);
    if (!slot) return 0;
    int64_t cur = _ftelli64(slot->fp);
    if (slot->mode == VB6_FMODE_RANDOM) {
        return (cur / slot->rec_len) + 1;
    }
    return cur + 1;
}

void vb6_file_seek_set(int32_t file_num, int64_t pos1) {
    Vb6FileSlot* slot = vb6_get_open_file(file_num);
    if (!slot) return;
    if (pos1 < 1) {
        vb6_err_raise(63, "VBA", "Bad record number", NULL, 0);
        return;
    }
    int64_t byte_off = (slot->mode == VB6_FMODE_RANDOM)
        ? (pos1 - 1) * (int64_t)slot->rec_len
        : (pos1 - 1);
    _fseeki64(slot->fp, byte_off, SEEK_SET);
}

char* vb6_file_line_input(int32_t file_num) {
    Vb6FileSlot* slot = vb6_get_open_file(file_num);
    if (!slot) return _strdup("");
    if (slot->mode != VB6_FMODE_INPUT && slot->mode != VB6_FMODE_BINARY) {
        vb6_err_raise(54, "VBA", "Bad file mode", NULL, 0);
        return _strdup("");
    }
    int ch = fgetc(slot->fp);
    if (ch == EOF) {
        vb6_err_raise(62, "VBA", "Input past end of file", NULL, 0);
        return _strdup("");
    }
    size_t cap = 128;
    size_t len = 0;
    char* buf = (char*)malloc(cap);
    if (!buf) return _strdup("");
    while (ch != EOF && ch != '\n') {
        if (ch == '\r') {
            int next = fgetc(slot->fp);
            if (next != '\n' && next != EOF) {
                ungetc(next, slot->fp);
            }
            break;
        }
        if (len + 1 >= cap) {
            cap *= 2;
            char* nb = (char*)realloc(buf, cap);
            if (!nb) break;
            buf = nb;
        }
        buf[len++] = (char)ch;
        ch = fgetc(slot->fp);
    }
    buf[len] = '\0';
    return buf;
}

void vb6_file_input_var(int32_t file_num, Vb6Variant* out_val) {
    if (!out_val) return;
    vb6_variant_init(out_val);
    Vb6FileSlot* slot = vb6_get_open_file(file_num);
    if (!slot) return;
    if (slot->mode != VB6_FMODE_INPUT && slot->mode != VB6_FMODE_BINARY) {
        vb6_err_raise(54, "VBA", "Bad file mode", NULL, 0);
        return;
    }

    int ch;
    do {
        ch = fgetc(slot->fp);
    } while (ch == ' ' || ch == '\t' || ch == '\r' || ch == '\n');

    if (ch == EOF) {
        vb6_err_raise(62, "VBA", "Input past end of file", NULL, 0);
        return;
    }

    size_t cap = 64, len = 0;
    char* buf = (char*)malloc(cap);
    if (!buf) return;

    if (ch == '"') {
        while ((ch = fgetc(slot->fp)) != EOF) {
            if (ch == '"') {
                int next = fgetc(slot->fp);
                if (next == '"') {
                    // escaped quote
                } else {
                    while (next == ' ' || next == '\t') next = fgetc(slot->fp);
                    if (next == '\r') {
                        int lf = fgetc(slot->fp);
                        if (lf != '\n' && lf != EOF) ungetc(lf, slot->fp);
                    } else if (next != ',' && next != '\n' && next != EOF) {
                        ungetc(next, slot->fp);
                    }
                    break;
                }
            }
            if (len + 1 >= cap) { cap *= 2; buf = (char*)realloc(buf, cap); }
            buf[len++] = (char)ch;
        }
        buf[len] = '\0';
        vb6_variant_from_str(out_val, buf);
        free(buf);
        return;
    }

    while (ch != EOF && ch != ',' && ch != '\r' && ch != '\n') {
        if (len + 1 >= cap) { cap *= 2; buf = (char*)realloc(buf, cap); }
        buf[len++] = (char)ch;
        ch = fgetc(slot->fp);
    }
    if (ch == '\r') {
        int lf = fgetc(slot->fp);
        if (lf != '\n' && lf != EOF) ungetc(lf, slot->fp);
    }
    while (len > 0 && (buf[len - 1] == ' ' || buf[len - 1] == '\t')) {
        len--;
    }
    buf[len] = '\0';

    if (_stricmp(buf, "#TRUE#") == 0) {
        vb6_variant_from_bool(out_val, -1);
    } else if (_stricmp(buf, "#FALSE#") == 0) {
        vb6_variant_from_bool(out_val, 0);
    } else if (_stricmp(buf, "#NULL#") == 0) {
        vb6_variant_from_null(out_val);
    } else if (len > 0) {
        char* endp = NULL;
        long lval = strtol(buf, &endp, 10);
        if (endp && *endp == '\0') {
            vb6_variant_from_i32(out_val, (int32_t)lval);
        } else {
            double dval = strtod(buf, &endp);
            if (endp && *endp == '\0') {
                vb6_variant_from_f64(out_val, dval);
            } else {
                vb6_variant_from_str(out_val, buf);
            }
        }
    } else {
        vb6_variant_from_str(out_val, "");
    }
    free(buf);
}

static void vb6_file_apply_pos(Vb6FileSlot* slot, int64_t pos1) {
    if (pos1 > 0) {
        int64_t off = (slot->mode == VB6_FMODE_RANDOM)
            ? (pos1 - 1) * (int64_t)slot->rec_len
            : (pos1 - 1);
        _fseeki64(slot->fp, off, SEEK_SET);
    }
}

void vb6_file_put_bytes(int32_t file_num, int64_t pos1, const void* data, int64_t size) {
    Vb6FileSlot* slot = vb6_get_open_file(file_num);
    if (!slot || !data || size <= 0) return;
    if (slot->mode != VB6_FMODE_BINARY && slot->mode != VB6_FMODE_RANDOM) {
        vb6_err_raise(54, "VBA", "Bad file mode", NULL, 0);
        return;
    }
    vb6_file_apply_pos(slot, pos1);
    int64_t start_off = _ftelli64(slot->fp);
    fwrite(data, 1, (size_t)size, slot->fp);
    if (slot->mode == VB6_FMODE_RANDOM && size < slot->rec_len) {
        int64_t pad = (int64_t)slot->rec_len - size;
        for (int64_t i = 0; i < pad; i++) fputc(0, slot->fp);
    } else if (slot->mode == VB6_FMODE_RANDOM && size > slot->rec_len) {
        _fseeki64(slot->fp, start_off + slot->rec_len, SEEK_SET);
    }
    fflush(slot->fp);
}

void vb6_file_get_bytes(int32_t file_num, int64_t pos1, void* data, int64_t size) {
    Vb6FileSlot* slot = vb6_get_open_file(file_num);
    if (!slot || !data || size <= 0) return;
    if (slot->mode != VB6_FMODE_BINARY && slot->mode != VB6_FMODE_RANDOM) {
        vb6_err_raise(54, "VBA", "Bad file mode", NULL, 0);
        return;
    }
    vb6_file_apply_pos(slot, pos1);
    int64_t start_off = _ftelli64(slot->fp);
    memset(data, 0, (size_t)size);
    fread(data, 1, (size_t)size, slot->fp);
    if (slot->mode == VB6_FMODE_RANDOM) {
        _fseeki64(slot->fp, start_off + slot->rec_len, SEEK_SET);
    }
}

void vb6_file_put_str(int32_t file_num, int64_t pos1, const char* s) {
    Vb6FileSlot* slot = vb6_get_open_file(file_num);
    if (!slot) return;
    if (slot->mode != VB6_FMODE_BINARY && slot->mode != VB6_FMODE_RANDOM) {
        vb6_err_raise(54, "VBA", "Bad file mode", NULL, 0);
        return;
    }
    vb6_file_apply_pos(slot, pos1);
    const char* text = s ? s : "";
    uint16_t len = (uint16_t)strlen(text);
    if (slot->mode == VB6_FMODE_RANDOM) {
        int64_t start_off = _ftelli64(slot->fp);
        fwrite(&len, sizeof(uint16_t), 1, slot->fp);
        fwrite(text, 1, len, slot->fp);
        int64_t written = 2 + len;
        for (int64_t i = written; i < slot->rec_len; i++) fputc(0, slot->fp);
        _fseeki64(slot->fp, start_off + slot->rec_len, SEEK_SET);
    } else {
        if (len > 0) fwrite(text, 1, len, slot->fp);
    }
    fflush(slot->fp);
}

char* vb6_file_get_str(int32_t file_num, int64_t pos1, int32_t cur_len) {
    Vb6FileSlot* slot = vb6_get_open_file(file_num);
    if (!slot) return _strdup("");
    if (slot->mode != VB6_FMODE_BINARY && slot->mode != VB6_FMODE_RANDOM) {
        vb6_err_raise(54, "VBA", "Bad file mode", NULL, 0);
        return _strdup("");
    }
    vb6_file_apply_pos(slot, pos1);
    if (slot->mode == VB6_FMODE_RANDOM) {
        int64_t start_off = _ftelli64(slot->fp);
        uint16_t len = 0;
        if (fread(&len, sizeof(uint16_t), 1, slot->fp) != 1) {
            return _strdup("");
        }
        char* buf = (char*)malloc((size_t)len + 1);
        if (!buf) return _strdup("");
        size_t got = fread(buf, 1, len, slot->fp);
        buf[got] = '\0';
        _fseeki64(slot->fp, start_off + slot->rec_len, SEEK_SET);
        return buf;
    } else {
        if (cur_len <= 0) return _strdup("");
        char* buf = (char*)malloc((size_t)cur_len + 1);
        if (!buf) return _strdup("");
        size_t got = fread(buf, 1, (size_t)cur_len, slot->fp);
        buf[got] = '\0';
        return buf;
    }
}

// -------------------------------------------------------------
// Expanded Controls: ListBox, ComboBox, PictureBox, ScrollBars, Menus
// -------------------------------------------------------------

typedef struct {
    void* owner;
    char** items;
    int32_t count;
    int32_t capacity;
    int32_t list_index;
    char* text;
} Vb6ListStore;

#define VB6_MAX_LISTSTORES 512
static Vb6ListStore s_liststores[VB6_MAX_LISTSTORES];
static int32_t s_liststore_count = 0;

static Vb6ListStore* vb6_ensure_liststore(void* owner) {
    if (!owner) return NULL;
    for (int32_t i = 0; i < s_liststore_count; i++) {
        if (s_liststores[i].owner == owner) return &s_liststores[i];
    }
    if (s_liststore_count >= VB6_MAX_LISTSTORES) return NULL;
    Vb6ListStore* st = &s_liststores[s_liststore_count++];
    st->owner = owner;
    st->items = NULL;
    st->count = 0;
    st->capacity = 0;
    st->list_index = -1;
    st->text = _strdup("");
    return st;
}

static int64_t vb6_liststore_hwnd(void* owner) {
    return owner ? *(int64_t*)owner : 0;
}

int32_t vb6_liststore_add(void* owner, int32_t is_combo, const char* item, int32_t index) {
    Vb6ListStore* st = vb6_ensure_liststore(owner);
    if (!st) return -1;
    const char* s = item ? item : "";
    int32_t pos = (index < 0 || index > st->count) ? st->count : index;
    if (st->count >= st->capacity) {
        int32_t ncap = (st->capacity == 0) ? 8 : st->capacity * 2;
        st->items = (char**)realloc(st->items, (size_t)ncap * sizeof(char*));
        st->capacity = ncap;
    }
    for (int32_t i = st->count; i > pos; i--) {
        st->items[i] = st->items[i - 1];
    }
    st->items[pos] = _strdup(s);
    st->count++;
    int64_t hwnd_i64 = vb6_liststore_hwnd(owner);
    if (hwnd_i64 != 0) {
        HWND hwnd = (HWND)(intptr_t)hwnd_i64;
        UINT msg = is_combo ? CB_INSERTSTRING : LB_INSERTSTRING;
        SendMessageA(hwnd, msg, (WPARAM)pos, (LPARAM)s);
    }
    return pos;
}

void vb6_liststore_remove(void* owner, int32_t is_combo, int32_t index) {
    Vb6ListStore* st = vb6_ensure_liststore(owner);
    if (!st || index < 0 || index >= st->count) {
        vb6_err_raise(5, "VBA", "Invalid procedure call or argument", NULL, 0);
        return;
    }
    free(st->items[index]);
    for (int32_t i = index; i + 1 < st->count; i++) {
        st->items[i] = st->items[i + 1];
    }
    st->count--;
    if (st->list_index >= st->count) st->list_index = st->count - 1;
    int64_t hwnd_i64 = vb6_liststore_hwnd(owner);
    if (hwnd_i64 != 0) {
        HWND hwnd = (HWND)(intptr_t)hwnd_i64;
        SendMessageA(hwnd, is_combo ? CB_DELETESTRING : LB_DELETESTRING, (WPARAM)index, 0);
    }
}

void vb6_liststore_clear(void* owner, int32_t is_combo) {
    Vb6ListStore* st = vb6_ensure_liststore(owner);
    if (!st) return;
    for (int32_t i = 0; i < st->count; i++) free(st->items[i]);
    st->count = 0;
    st->list_index = -1;
    int64_t hwnd_i64 = vb6_liststore_hwnd(owner);
    if (hwnd_i64 != 0) {
        HWND hwnd = (HWND)(intptr_t)hwnd_i64;
        SendMessageA(hwnd, is_combo ? CB_RESETCONTENT : LB_RESETCONTENT, 0, 0);
    }
}

int32_t vb6_liststore_count(void* owner, int32_t is_combo) {
    (void)is_combo;
    Vb6ListStore* st = vb6_ensure_liststore(owner);
    return st ? st->count : 0;
}

char* vb6_liststore_get(void* owner, int32_t is_combo, int32_t index) {
    (void)is_combo;
    Vb6ListStore* st = vb6_ensure_liststore(owner);
    if (!st || index < 0 || index >= st->count) return _strdup("");
    return _strdup(st->items[index]);
}

int32_t vb6_liststore_get_index(void* owner, int32_t is_combo) {
    Vb6ListStore* st = vb6_ensure_liststore(owner);
    int64_t hwnd_i64 = vb6_liststore_hwnd(owner);
    if (hwnd_i64 != 0) {
        HWND hwnd = (HWND)(intptr_t)hwnd_i64;
        LRESULT idx = SendMessageA(hwnd, is_combo ? CB_GETCURSEL : LB_GETCURSEL, 0, 0);
        if (st) st->list_index = (int32_t)idx;
        return (int32_t)idx;
    }
    return st ? st->list_index : -1;
}

void vb6_liststore_set_index(void* owner, int32_t is_combo, int32_t index) {
    Vb6ListStore* st = vb6_ensure_liststore(owner);
    if (st) {
        if (index >= -1 && index < st->count) {
            st->list_index = index;
            if (st->text) free(st->text);
            st->text = _strdup((index >= 0) ? st->items[index] : "");
        }
    }
    int64_t hwnd_i64 = vb6_liststore_hwnd(owner);
    if (hwnd_i64 != 0) {
        HWND hwnd = (HWND)(intptr_t)hwnd_i64;
        SendMessageA(hwnd, is_combo ? CB_SETCURSEL : LB_SETCURSEL, (WPARAM)index, 0);
    }
}

char* vb6_liststore_get_text(void* owner, int32_t is_combo) {
    Vb6ListStore* st = vb6_ensure_liststore(owner);
    int64_t hwnd_i64 = vb6_liststore_hwnd(owner);
    if (hwnd_i64 != 0 && is_combo) {
        return vb6_control_get_text((void*)(intptr_t)hwnd_i64);
    }
    if (!st) return _strdup("");
    int32_t idx = vb6_liststore_get_index(owner, is_combo);
    if (idx >= 0 && idx < st->count) {
        return _strdup(st->items[idx]);
    }
    return _strdup(st->text ? st->text : "");
}

void vb6_liststore_set_text(void* owner, int32_t is_combo, const char* s) {
    Vb6ListStore* st = vb6_ensure_liststore(owner);
    int64_t hwnd_i64 = vb6_liststore_hwnd(owner);
    if (st) {
        if (st->text) free(st->text);
        st->text = _strdup(s ? s : "");
        if (!is_combo) {
            for (int32_t i = 0; i < st->count; i++) {
                if (strcmp(st->items[i], st->text) == 0) {
                    vb6_liststore_set_index(owner, 0, i);
                    return;
                }
            }
        }
    }
    if (hwnd_i64 != 0 && is_combo) {
        SetWindowTextA((HWND)(intptr_t)hwnd_i64, s ? s : "");
    }
}

int64_t vb6_control_create_listbox(int64_t parent_i64, void* owner, int32_t left, int32_t top, int32_t width, int32_t height) {
    int x = (left > 500) ? (left / 15) : left;
    int y = (top > 500) ? (top / 15) : top;
    int w = (width > 500) ? (width / 15) : (width > 0 ? width : 120);
    int h = (height > 500) ? (height / 15) : (height > 0 ? height : 80);
    static int s_lb_id = 7500;
    HWND hwnd = CreateWindowExA(
        WS_EX_CLIENTEDGE, "LISTBOX", "",
        WS_CHILD | WS_VISIBLE | WS_VSCROLL | LBS_NOTIFY,
        x, y, w, h, (HWND)(intptr_t)parent_i64,
        (HMENU)(intptr_t)(s_lb_id++), GetModuleHandleA(NULL), NULL
    );
    Vb6ListStore* st = vb6_ensure_liststore(owner);
    if (hwnd && st) {
        for (int32_t i = 0; i < st->count; i++) {
            SendMessageA(hwnd, LB_ADDSTRING, 0, (LPARAM)st->items[i]);
        }
        if (st->list_index >= 0) {
            SendMessageA(hwnd, LB_SETCURSEL, (WPARAM)st->list_index, 0);
        }
    }
    return (int64_t)(intptr_t)hwnd;
}

int64_t vb6_control_create_combobox(int64_t parent_i64, void* owner, const char* text, int32_t left, int32_t top, int32_t width, int32_t height, int32_t style) {
    int x = (left > 500) ? (left / 15) : left;
    int y = (top > 500) ? (top / 15) : top;
    int w = (width > 500) ? (width / 15) : (width > 0 ? width : 120);
    int h = (height > 500) ? (height / 15) : (height > 0 ? height : 120);
    if (h < 100) h = 120;
    static int s_cb_id = 8000;
    DWORD cb_style = (style == 2) ? CBS_DROPDOWNLIST : ((style == 1) ? CBS_SIMPLE : CBS_DROPDOWN);
    HWND hwnd = CreateWindowExA(
        0, "COMBOBOX", text ? text : "",
        WS_CHILD | WS_VISIBLE | WS_VSCROLL | cb_style,
        x, y, w, h, (HWND)(intptr_t)parent_i64,
        (HMENU)(intptr_t)(s_cb_id++), GetModuleHandleA(NULL), NULL
    );
    Vb6ListStore* st = vb6_ensure_liststore(owner);
    if (hwnd && st) {
        for (int32_t i = 0; i < st->count; i++) {
            SendMessageA(hwnd, CB_ADDSTRING, 0, (LPARAM)st->items[i]);
        }
        if (st->list_index >= 0) {
            SendMessageA(hwnd, CB_SETCURSEL, (WPARAM)st->list_index, 0);
        } else if (text && text[0] != '\0') {
            SetWindowTextA(hwnd, text);
            if (st->text) free(st->text);
            st->text = _strdup(text);
        }
    }
    return (int64_t)(intptr_t)hwnd;
}

int64_t vb6_control_create_picturebox(int64_t parent_i64, int32_t left, int32_t top, int32_t width, int32_t height) {
    int x = (left > 500) ? (left / 15) : left;
    int y = (top > 500) ? (top / 15) : top;
    int w = (width > 500) ? (width / 15) : (width > 0 ? width : 150);
    int h = (height > 500) ? (height / 15) : (height > 0 ? height : 150);
    static int s_pb_id = 8500;
    HWND hwnd = CreateWindowExA(
        WS_EX_CLIENTEDGE, "STATIC", "",
        WS_CHILD | WS_VISIBLE | SS_NOTIFY,
        x, y, w, h, (HWND)(intptr_t)parent_i64,
        (HMENU)(intptr_t)(s_pb_id++), GetModuleHandleA(NULL), NULL
    );
    return (int64_t)(intptr_t)hwnd;
}

int64_t vb6_control_create_scrollbar(int64_t parent_i64, int32_t left, int32_t top, int32_t width, int32_t height, int32_t is_vert, int32_t min_val, int32_t max_val, int32_t val) {
    int x = (left > 500) ? (left / 15) : left;
    int y = (top > 500) ? (top / 15) : top;
    int w = (width > 500) ? (width / 15) : (width > 0 ? width : (is_vert ? 18 : 120));
    int h = (height > 500) ? (height / 15) : (height > 0 ? height : (is_vert ? 120 : 18));
    static int s_sb_id = 8800;
    HWND hwnd = CreateWindowExA(
        0, "SCROLLBAR", "",
        WS_CHILD | WS_VISIBLE | (is_vert ? SBS_VERT : SBS_HORZ),
        x, y, w, h, (HWND)(intptr_t)parent_i64,
        (HMENU)(intptr_t)(s_sb_id++), GetModuleHandleA(NULL), NULL
    );
    if (hwnd) {
        SetScrollRange(hwnd, SB_CTL, min_val, max_val, FALSE);
        SetScrollPos(hwnd, SB_CTL, val, TRUE);
    }
    return (int64_t)(intptr_t)hwnd;
}

int32_t vb6_scrollbar_get_value(int64_t hwnd_i64, int32_t fallback) {
    if (hwnd_i64 == 0) return fallback;
    return (int32_t)GetScrollPos((HWND)(intptr_t)hwnd_i64, SB_CTL);
}

void vb6_scrollbar_set_value(int64_t hwnd_i64, int32_t val) {
    if (hwnd_i64 != 0) {
        SetScrollPos((HWND)(intptr_t)hwnd_i64, SB_CTL, val, TRUE);
    }
}

void vb6_scrollbar_set_range(int64_t hwnd_i64, int32_t min_val, int32_t max_val) {
    if (hwnd_i64 != 0) {
        SetScrollRange((HWND)(intptr_t)hwnd_i64, SB_CTL, min_val, max_val, TRUE);
    }
}

int64_t vb6_menu_create_bar(void) {
    return (int64_t)(intptr_t)CreateMenu();
}

int64_t vb6_menu_create_popup(void) {
    return (int64_t)(intptr_t)CreatePopupMenu();
}

void vb6_menu_append_popup(int64_t parent_menu_i64, int64_t popup_menu_i64, const char* caption) {
    if (parent_menu_i64 && popup_menu_i64) {
        AppendMenuA((HMENU)(intptr_t)parent_menu_i64, MF_POPUP | MF_STRING, (UINT_PTR)(intptr_t)popup_menu_i64, caption ? caption : "");
    }
}

int64_t vb6_menu_append_item(int64_t parent_menu_i64, const char* caption, int32_t checked, int32_t enabled) {
    static int s_menu_item_id = 9100;
    int id = s_menu_item_id++;
    if (parent_menu_i64) {
        HMENU hm = (HMENU)(intptr_t)parent_menu_i64;
        if (caption && strcmp(caption, "-") == 0) {
            AppendMenuA(hm, MF_SEPARATOR, (UINT_PTR)id, NULL);
        } else {
            UINT flags = MF_STRING;
            if (checked) flags |= MF_CHECKED;
            if (!enabled) flags |= MF_GRAYED;
            AppendMenuA(hm, flags, (UINT_PTR)id, caption ? caption : "");
        }
    }
    return (int64_t)id;
}

void vb6_form_set_menu(int64_t form_hwnd_i64, int64_t menu_bar_i64) {
    if (form_hwnd_i64 && menu_bar_i64) {
        SetMenu((HWND)(intptr_t)form_hwnd_i64, (HMENU)(intptr_t)menu_bar_i64);
        DrawMenuBar((HWND)(intptr_t)form_hwnd_i64);
    }
}

// -------------------------------------------------------------
// VBA Date/Time, Format$, InputBox, Shell, App, and Screen
// -------------------------------------------------------------

double vb6_date_now(void) {
    SYSTEMTIME st;
    GetLocalTime(&st);
    double dt = 0.0;
    SystemTimeToVariantTime(&st, &dt);
    return dt;
}

double vb6_date_today(void) {
    SYSTEMTIME st;
    GetLocalTime(&st);
    st.wHour = 0; st.wMinute = 0; st.wSecond = 0; st.wMilliseconds = 0;
    double dt = 0.0;
    SystemTimeToVariantTime(&st, &dt);
    return floor(dt);
}

char* vb6_date_today_str(void) {
    SYSTEMTIME st;
    GetLocalTime(&st);
    char buf[32];
    sprintf_s(buf, sizeof(buf), "%02u-%02u-%04u", st.wMonth, st.wDay, st.wYear);
    return _strdup(buf);
}

double vb6_date_time(void) {
    SYSTEMTIME st;
    GetLocalTime(&st);
    return ((double)st.wHour * 3600.0 + (double)st.wMinute * 60.0 + (double)st.wSecond) / 86400.0;
}

char* vb6_date_time_str(void) {
    SYSTEMTIME st;
    GetLocalTime(&st);
    char buf[32];
    sprintf_s(buf, sizeof(buf), "%02u:%02u:%02u", st.wHour, st.wMinute, st.wSecond);
    return _strdup(buf);
}

double vb6_timer(void) {
    SYSTEMTIME st;
    GetLocalTime(&st);
    return (double)st.wHour * 3600.0 + (double)st.wMinute * 60.0 + (double)st.wSecond + (double)st.wMilliseconds / 1000.0;
}

static int vb6_days_in_month(int y, int m) {
    static const int dm[12] = { 31,28,31,30,31,30,31,31,30,31,30,31 };
    if (m == 2) {
        int leap = ((y % 4 == 0 && y % 100 != 0) || (y % 400 == 0));
        return leap ? 29 : 28;
    }
    if (m < 1 || m > 12) return 30;
    return dm[m - 1];
}

double vb6_date_serial(int32_t year, int32_t month, int32_t day) {
    if (year >= 0 && year <= 29) year += 2000;
    else if (year >= 30 && year <= 99) year += 1900;
    while (month > 12) { year++; month -= 12; }
    while (month < 1)  { year--; month += 12; }
    SYSTEMTIME st;
    memset(&st, 0, sizeof(st));
    st.wYear = (WORD)year;
    st.wMonth = (WORD)month;
    st.wDay = 1;
    double base = 0.0;
    SystemTimeToVariantTime(&st, &base);
    return base + (double)(day - 1);
}

double vb6_time_serial(int32_t hour, int32_t minute, int32_t second) {
    double total_secs = (double)hour * 3600.0 + (double)minute * 60.0 + (double)second;
    return total_secs / 86400.0;
}

int32_t vb6_date_year(double dt)   { SYSTEMTIME st; VariantTimeToSystemTime(dt, &st); return (int32_t)st.wYear; }
int32_t vb6_date_month(double dt)  { SYSTEMTIME st; VariantTimeToSystemTime(dt, &st); return (int32_t)st.wMonth; }
int32_t vb6_date_day(double dt)    { SYSTEMTIME st; VariantTimeToSystemTime(dt, &st); return (int32_t)st.wDay; }
int32_t vb6_date_hour(double dt)   { SYSTEMTIME st; VariantTimeToSystemTime(dt, &st); return (int32_t)st.wHour; }
int32_t vb6_date_minute(double dt) { SYSTEMTIME st; VariantTimeToSystemTime(dt, &st); return (int32_t)st.wMinute; }
int32_t vb6_date_second(double dt) { SYSTEMTIME st; VariantTimeToSystemTime(dt, &st); return (int32_t)st.wSecond; }

double vb6_date_add(const char* interval, double number, double dt) {
    if (!interval) return dt;
    int32_t n = (int32_t)number;
    if (_stricmp(interval, "d") == 0 || _stricmp(interval, "y") == 0 || _stricmp(interval, "w") == 0) {
        return dt + (double)n;
    } else if (_stricmp(interval, "ww") == 0) {
        return dt + (double)n * 7.0;
    } else if (_stricmp(interval, "h") == 0) {
        return dt + (double)n / 24.0;
    } else if (_stricmp(interval, "n") == 0) {
        return dt + (double)n / 1440.0;
    } else if (_stricmp(interval, "s") == 0) {
        return dt + (double)n / 86400.0;
    } else if (_stricmp(interval, "yyyy") == 0 || _stricmp(interval, "m") == 0 || _stricmp(interval, "q") == 0) {
        SYSTEMTIME st;
        if (!VariantTimeToSystemTime(dt, &st)) return dt;
        int y = (int)st.wYear;
        int m = (int)st.wMonth;
        int d = (int)st.wDay;
        if (_stricmp(interval, "yyyy") == 0) {
            y += n;
        } else {
            int add_m = (_stricmp(interval, "q") == 0) ? (n * 3) : n;
            int total_m = (y * 12 + (m - 1)) + add_m;
            y = total_m / 12;
            m = (total_m % 12) + 1;
            if (m <= 0) { m += 12; y--; }
        }
        int max_d = vb6_days_in_month(y, m);
        if (d > max_d) d = max_d;
        st.wYear = (WORD)y;
        st.wMonth = (WORD)m;
        st.wDay = (WORD)d;
        double out_dt = dt;
        SystemTimeToVariantTime(&st, &out_dt);
        return out_dt;
    }
    vb6_err_raise(5, "VBA", "Invalid procedure call or argument", NULL, 0);
    return dt;
}

int64_t vb6_date_diff(const char* interval, double dt1, double dt2) {
    if (!interval) return 0;
    if (_stricmp(interval, "d") == 0 || _stricmp(interval, "y") == 0 || _stricmp(interval, "w") == 0) {
        return (int64_t)(floor(dt2) - floor(dt1));
    } else if (_stricmp(interval, "ww") == 0) {
        return (int64_t)((floor(dt2) - floor(dt1)) / 7.0);
    } else if (_stricmp(interval, "h") == 0) {
        return (int64_t)llround((dt2 - dt1) * 24.0);
    } else if (_stricmp(interval, "n") == 0) {
        return (int64_t)llround((dt2 - dt1) * 1440.0);
    } else if (_stricmp(interval, "s") == 0) {
        return (int64_t)llround((dt2 - dt1) * 86400.0);
    } else {
        SYSTEMTIME st1, st2;
        VariantTimeToSystemTime(dt1, &st1);
        VariantTimeToSystemTime(dt2, &st2);
        if (_stricmp(interval, "yyyy") == 0) {
            return (int64_t)st2.wYear - (int64_t)st1.wYear;
        } else if (_stricmp(interval, "m") == 0) {
            return ((int64_t)st2.wYear - (int64_t)st1.wYear) * 12 + ((int64_t)st2.wMonth - (int64_t)st1.wMonth);
        } else if (_stricmp(interval, "q") == 0) {
            int q1 = ((int)st1.wMonth - 1) / 3;
            int q2 = ((int)st2.wMonth - 1) / 3;
            return ((int64_t)st2.wYear - (int64_t)st1.wYear) * 4 + (q2 - q1);
        }
    }
    return 0;
}

static void vb6_format_thousands(double val, int decimals, char* out, size_t out_sz) {
    char raw[128];
    int neg = (val < 0.0);
    if (neg) val = -val;
    sprintf_s(raw, sizeof(raw), "%.*f", decimals, val);
    char* dot = strchr(raw, '.');
    size_t int_len = dot ? (size_t)(dot - raw) : strlen(raw);
    char formatted[160];
    size_t p = 0;
    if (neg) formatted[p++] = '-';
    for (size_t i = 0; i < int_len; i++) {
        if (i > 0 && ((int_len - i) % 3 == 0)) {
            formatted[p++] = ',';
        }
        formatted[p++] = raw[i];
    }
    if (dot) {
        strcpy_s(formatted + p, sizeof(formatted) - p, dot);
    } else {
        formatted[p] = '\0';
    }
    strncpy_s(out, out_sz, formatted, _TRUNCATE);
}

char* vb6_format(const Vb6Variant* val, const char* fmt) {
    if (!val) return _strdup("");
    if (!fmt || fmt[0] == '\0') {
        if (val->vt == VT_DATE) {
            SYSTEMTIME st;
            if (VariantTimeToSystemTime(val->data.dblVal, &st)) {
                char buf[64];
                if (st.wHour == 0 && st.wMinute == 0 && st.wSecond == 0) {
                    sprintf_s(buf, sizeof(buf), "%04u-%02u-%02u", st.wYear, st.wMonth, st.wDay);
                } else {
                    sprintf_s(buf, sizeof(buf), "%04u-%02u-%02u %02u:%02u:%02u",
                        st.wYear, st.wMonth, st.wDay, st.wHour, st.wMinute, st.wSecond);
                }
                return _strdup(buf);
            }
        }
        return vb6_variant_to_str((Vb6Variant*)val);
    }

    // String case transforms
    if (strcmp(fmt, ">") == 0) {
        char* s = vb6_variant_to_str((Vb6Variant*)val);
        for (char* p = s; p && *p; p++) *p = (char)toupper((unsigned char)*p);
        return s;
    }
    if (strcmp(fmt, "<") == 0) {
        char* s = vb6_variant_to_str((Vb6Variant*)val);
        for (char* p = s; p && *p; p++) *p = (char)tolower((unsigned char)*p);
        return s;
    }

    // Date formats if format contains yyyy, dd, hh, nn, ss or named date format
    if (_stricmp(fmt, "Short Date") == 0 || strstr(fmt, "yyyy") || strstr(fmt, "YYYY") ||
        strstr(fmt, "dd") || strstr(fmt, "DD") || strstr(fmt, "hh") || strstr(fmt, "HH") ||
        _stricmp(fmt, "Long Time") == 0) {
        double dt = vb6_variant_to_f64(val);
        SYSTEMTIME st;
        if (!VariantTimeToSystemTime(dt, &st)) return _strdup("");
        char buf[256];
        if (_stricmp(fmt, "Short Date") == 0) {
            sprintf_s(buf, sizeof(buf), "%04u-%02u-%02u", st.wYear, st.wMonth, st.wDay);
            return _strdup(buf);
        }
        if (_stricmp(fmt, "Long Time") == 0) {
            sprintf_s(buf, sizeof(buf), "%02u:%02u:%02u", st.wHour, st.wMinute, st.wSecond);
            return _strdup(buf);
        }
        size_t o = 0;
        const char* p = fmt;
        while (*p && o + 8 < sizeof(buf)) {
            if (_strnicmp(p, "yyyy", 4) == 0) {
                o += sprintf_s(buf + o, sizeof(buf) - o, "%04u", st.wYear); p += 4;
            } else if (_strnicmp(p, "yy", 2) == 0) {
                o += sprintf_s(buf + o, sizeof(buf) - o, "%02u", st.wYear % 100); p += 2;
            } else if (_strnicmp(p, "mm", 2) == 0) {
                // If preceded by hh:, treat mm as minutes
                if (p >= fmt + 3 && (*(p - 1) == ':')) {
                    o += sprintf_s(buf + o, sizeof(buf) - o, "%02u", st.wMinute);
                } else {
                    o += sprintf_s(buf + o, sizeof(buf) - o, "%02u", st.wMonth);
                }
                p += 2;
            } else if (_strnicmp(p, "dd", 2) == 0) {
                o += sprintf_s(buf + o, sizeof(buf) - o, "%02u", st.wDay); p += 2;
            } else if (_strnicmp(p, "hh", 2) == 0) {
                o += sprintf_s(buf + o, sizeof(buf) - o, "%02u", st.wHour); p += 2;
            } else if (_strnicmp(p, "nn", 2) == 0) {
                o += sprintf_s(buf + o, sizeof(buf) - o, "%02u", st.wMinute); p += 2;
            } else if (_strnicmp(p, "ss", 2) == 0) {
                o += sprintf_s(buf + o, sizeof(buf) - o, "%02u", st.wSecond); p += 2;
            } else {
                buf[o++] = *p++;
            }
        }
        buf[o] = '\0';
        return _strdup(buf);
    }

    // Named numeric/boolean formats
    double dval = vb6_variant_to_f64(val);
    char buf[160];
    if (_stricmp(fmt, "Fixed") == 0) {
        sprintf_s(buf, sizeof(buf), "%.2f", dval);
        return _strdup(buf);
    }
    if (_stricmp(fmt, "Standard") == 0) {
        vb6_format_thousands(dval, 2, buf, sizeof(buf));
        return _strdup(buf);
    }
    if (_stricmp(fmt, "Currency") == 0) {
        char tmp[128];
        vb6_format_thousands(fabs(dval), 2, tmp, sizeof(tmp));
        if (dval < 0.0) sprintf_s(buf, sizeof(buf), "($%s)", tmp);
        else sprintf_s(buf, sizeof(buf), "$%s", tmp);
        return _strdup(buf);
    }
    if (_stricmp(fmt, "Percent") == 0) {
        sprintf_s(buf, sizeof(buf), "%.2f%%", dval * 100.0);
        return _strdup(buf);
    }
    if (_stricmp(fmt, "Yes/No") == 0) return _strdup(dval != 0.0 ? "Yes" : "No");
    if (_stricmp(fmt, "True/False") == 0) return _strdup(dval != 0.0 ? "True" : "False");
    if (_stricmp(fmt, "On/Off") == 0) return _strdup(dval != 0.0 ? "On" : "Off");
    if (_stricmp(fmt, "Hex") == 0) {
        sprintf_s(buf, sizeof(buf), "%X", (unsigned int)(int32_t)dval);
        return _strdup(buf);
    }

    // Custom numeric patterns: e.g., "0000", "0.00", "#,##0.00", "#,##0"
    int has_comma = (strchr(fmt, ',') != NULL);
    const char* dot = strchr(fmt, '.');
    int decimals = 0;
    if (dot) {
        for (const char* q = dot + 1; *q == '0' || *q == '#'; q++) decimals++;
    }
    if (has_comma) {
        vb6_format_thousands(dval, decimals, buf, sizeof(buf));
        return _strdup(buf);
    }
    int zero_pad = 0;
    const char* end_int = dot ? dot : (fmt + strlen(fmt));
    int all_zeros = (end_int > fmt);
    for (const char* q = fmt; q < end_int; q++) {
        if (*q == '0') zero_pad++;
        else all_zeros = 0;
    }
    if (all_zeros && decimals == 0) {
        int32_t iv = (int32_t)llround(dval);
        if (iv < 0) sprintf_s(buf, sizeof(buf), "-%0*d", zero_pad, -iv);
        else sprintf_s(buf, sizeof(buf), "%0*d", zero_pad, iv);
        return _strdup(buf);
    }
    if (dot || zero_pad > 0 || strchr(fmt, '#')) {
        sprintf_s(buf, sizeof(buf), "%.*f", decimals, dval);
        return _strdup(buf);
    }

    return vb6_variant_to_str((Vb6Variant*)val);
}

// --- InputBox ---
typedef struct {
    HWND hEdit;
    int done;
    int accepted;
    char result[1024];
} Vb6InputBoxCtx;

static LRESULT CALLBACK Vb6InputBoxWndProc(HWND hwnd, UINT msg, WPARAM wParam, LPARAM lParam) {
    Vb6InputBoxCtx* ctx = (Vb6InputBoxCtx*)GetWindowLongPtrA(hwnd, GWLP_USERDATA);
    switch (msg) {
        case WM_COMMAND:
            if (ctx && HIWORD(wParam) == BN_CLICKED) {
                WORD id = LOWORD(wParam);
                if (id == IDOK) {
                    GetWindowTextA(ctx->hEdit, ctx->result, sizeof(ctx->result));
                    ctx->accepted = 1;
                    ctx->done = 1;
                    DestroyWindow(hwnd);
                    return 0;
                } else if (id == IDCANCEL) {
                    ctx->result[0] = '\0';
                    ctx->accepted = 0;
                    ctx->done = 1;
                    DestroyWindow(hwnd);
                    return 0;
                }
            }
            break;
        case WM_CLOSE:
            if (ctx) {
                ctx->result[0] = '\0';
                ctx->done = 1;
            }
            DestroyWindow(hwnd);
            return 0;
    }
    return DefWindowProcA(hwnd, msg, wParam, lParam);
}

char* vb6_inputbox(const char* prompt, const char* title, const char* default_val) {
    const char* mock = getenv("VB7_INPUTBOX_MOCK");
    if (mock) {
        if (strcmp(mock, "__DEFAULT__") == 0) {
            return _strdup(default_val ? default_val : "");
        }
        return _strdup(mock);
    }

    static int s_ib_reg = 0;
    if (!s_ib_reg) {
        s_ib_reg = 1;
        WNDCLASSEXA wc;
        memset(&wc, 0, sizeof(wc));
        wc.cbSize = sizeof(wc);
        wc.lpfnWndProc = Vb6InputBoxWndProc;
        wc.hInstance = GetModuleHandleA(NULL);
        wc.hCursor = LoadCursorA(NULL, IDC_ARROW);
        wc.hbrBackground = (HBRUSH)(COLOR_BTNFACE + 1);
        wc.lpszClassName = "VB7_InputBox_Class";
        RegisterClassExA(&wc);
    }

    Vb6InputBoxCtx ctx;
    memset(&ctx, 0, sizeof(ctx));
    HWND dlg = CreateWindowExA(
        WS_EX_DLGMODALFRAME, "VB7_InputBox_Class",
        (title && title[0]) ? title : "ViBa7",
        WS_POPUP | WS_CAPTION | WS_SYSMENU | WS_VISIBLE,
        200, 200, 360, 150, NULL, NULL, GetModuleHandleA(NULL), NULL
    );
    if (!dlg) return _strdup(default_val ? default_val : "");
    SetWindowLongPtrA(dlg, GWLP_USERDATA, (LONG_PTR)&ctx);
    CreateWindowExA(0, "STATIC", prompt ? prompt : "", WS_CHILD | WS_VISIBLE, 12, 12, 240, 48, dlg, NULL, GetModuleHandleA(NULL), NULL);
    ctx.hEdit = CreateWindowExA(WS_EX_CLIENTEDGE, "EDIT", default_val ? default_val : "", WS_CHILD | WS_VISIBLE | ES_AUTOHSCROLL, 12, 74, 325, 24, dlg, NULL, GetModuleHandleA(NULL), NULL);
    CreateWindowExA(0, "BUTTON", "OK", WS_CHILD | WS_VISIBLE | BS_DEFPUSHBUTTON, 262, 12, 75, 25, dlg, (HMENU)(intptr_t)IDOK, GetModuleHandleA(NULL), NULL);
    CreateWindowExA(0, "BUTTON", "Cancel", WS_CHILD | WS_VISIBLE | BS_PUSHBUTTON, 262, 42, 75, 25, dlg, (HMENU)(intptr_t)IDCANCEL, GetModuleHandleA(NULL), NULL);
    SetFocus(ctx.hEdit);

    MSG msg;
    while (!ctx.done && GetMessageA(&msg, NULL, 0, 0) > 0) {
        if (msg.message == WM_KEYDOWN && msg.wParam == VK_RETURN) {
            SendMessageA(dlg, WM_COMMAND, MAKEWPARAM(IDOK, BN_CLICKED), 0);
            break;
        } else if (msg.message == WM_KEYDOWN && msg.wParam == VK_ESCAPE) {
            SendMessageA(dlg, WM_COMMAND, MAKEWPARAM(IDCANCEL, BN_CLICKED), 0);
            break;
        }
        TranslateMessage(&msg);
        DispatchMessageA(&msg);
    }
    return _strdup(ctx.accepted ? ctx.result : "");
}

// --- Shell ---
int32_t vb6_shell(const char* cmd_line, int32_t window_style) {
    if (!cmd_line || cmd_line[0] == '\0') {
        vb6_err_raise(5, "VBA", "Invalid procedure call or argument", NULL, 0);
        return 0;
    }
    STARTUPINFOA si;
    PROCESS_INFORMATION pi;
    memset(&si, 0, sizeof(si));
    memset(&pi, 0, sizeof(pi));
    si.cb = sizeof(si);
    si.dwFlags = STARTF_USESHOWWINDOW;
    switch (window_style) {
        case 0: si.wShowWindow = SW_HIDE; break;
        case 2: si.wShowWindow = SW_SHOWMINIMIZED; break;
        case 3: si.wShowWindow = SW_SHOWMAXIMIZED; break;
        case 4: si.wShowWindow = SW_SHOWNOACTIVATE; break;
        case 6: si.wShowWindow = SW_SHOWMINNOACTIVE; break;
        default: si.wShowWindow = SW_SHOWNORMAL; break;
    }
    char* mutable_cmd = _strdup(cmd_line);
    BOOL ok = CreateProcessA(NULL, mutable_cmd, NULL, NULL, FALSE, 0, NULL, NULL, &si, &pi);
    free(mutable_cmd);
    if (!ok) {
        vb6_err_raise(53, "VBA", "File not found", NULL, 0);
        return 0;
    }
    DWORD pid = pi.dwProcessId;
    CloseHandle(pi.hThread);
    CloseHandle(pi.hProcess);
    return (int32_t)pid;
}

// --- App & Screen Objects ---
static char s_app_title[256] = "";
static int32_t s_screen_mouse_ptr = 0;

char* vb6_app_get_path(void) {
    char buf[MAX_PATH];
    DWORD len = GetModuleFileNameA(NULL, buf, MAX_PATH);
    if (len == 0) return _strdup(".");
    char* slash = strrchr(buf, '\\');
    if (!slash) slash = strrchr(buf, '/');
    if (slash) {
        if (slash - buf == 2 && buf[1] == ':') {
            slash[1] = '\0'; // Root drive e.g. "C:\"
        } else {
            *slash = '\0';
        }
    }
    return _strdup(buf);
}

char* vb6_app_get_exename(void) {
    char buf[MAX_PATH];
    DWORD len = GetModuleFileNameA(NULL, buf, MAX_PATH);
    if (len == 0) return _strdup("App");
    char* slash = strrchr(buf, '\\');
    if (!slash) slash = strrchr(buf, '/');
    const char* base = slash ? (slash + 1) : buf;
    char* out = _strdup(base);
    char* dot = strrchr(out, '.');
    if (dot && _stricmp(dot, ".exe") == 0) *dot = '\0';
    return out;
}

char* vb6_app_get_title(void) {
    if (s_app_title[0] != '\0') return _strdup(s_app_title);
    return vb6_app_get_exename();
}

void vb6_app_set_title(const char* title) {
    if (title) strncpy_s(s_app_title, sizeof(s_app_title), title, _TRUNCATE);
    else s_app_title[0] = '\0';
}

int32_t vb6_app_get_major(void) { return 1; }
int32_t vb6_app_get_minor(void) { return 0; }
int32_t vb6_app_get_revision(void) { return 0; }
int64_t vb6_app_get_hinstance(void) { return (int64_t)(intptr_t)GetModuleHandleA(NULL); }

int32_t vb6_screen_get_twips_per_pixel_x(void) {
    HDC hdc = GetDC(NULL);
    int dpi = hdc ? GetDeviceCaps(hdc, LOGPIXELSX) : 96;
    if (hdc) ReleaseDC(NULL, hdc);
    return (dpi > 0) ? (1440 / dpi) : 15;
}

int32_t vb6_screen_get_twips_per_pixel_y(void) {
    HDC hdc = GetDC(NULL);
    int dpi = hdc ? GetDeviceCaps(hdc, LOGPIXELSY) : 96;
    if (hdc) ReleaseDC(NULL, hdc);
    return (dpi > 0) ? (1440 / dpi) : 15;
}

int32_t vb6_screen_get_width(void) {
    return (int32_t)GetSystemMetrics(SM_CXSCREEN) * vb6_screen_get_twips_per_pixel_x();
}

int32_t vb6_screen_get_height(void) {
    return (int32_t)GetSystemMetrics(SM_CYSCREEN) * vb6_screen_get_twips_per_pixel_y();
}

int32_t vb6_screen_get_mousepointer(void) { return s_screen_mouse_ptr; }
void vb6_screen_set_mousepointer(int32_t mp) { s_screen_mouse_ptr = mp; }
