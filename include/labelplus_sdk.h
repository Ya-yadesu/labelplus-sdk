#ifndef LABELPLUS_SDK_H
#define LABELPLUS_SDK_H

#include <stddef.h>
#include <stdint.h>
#ifndef __cplusplus
#  include <stdbool.h>
#endif

#ifndef LP_CALL
#  if defined(_WIN32) && (defined(_MSC_VER) || defined(__MINGW32__) || defined(__CYGWIN__))
#    define LP_CALL __stdcall
#  else
#    define LP_CALL
#  endif
#endif

#ifndef LP_API
#  if defined(_WIN32) && defined(LP_SDK_SHARED)
#    define LP_API __declspec(dllimport)
#  else
#    define LP_API
#  endif
#endif

#if defined(_WIN32)
typedef unsigned long lp_ulong_t;
#else
typedef uint32_t lp_ulong_t;
#endif

#ifndef _HRESULT_DEFINED
#  define _HRESULT_DEFINED
#  if defined(_WIN32)
typedef long HRESULT;
#  else
typedef int32_t HRESULT;
#  endif
#endif

#ifndef SUCCEEDED
#  define SUCCEEDED(hr) (((HRESULT)(hr)) >= 0)
#endif
#ifndef FAILED
#  define FAILED(hr) (((HRESULT)(hr)) < 0)
#endif

#ifndef S_OK
#  define S_OK ((HRESULT)0x00000000u)
#endif
#ifndef E_NOINTERFACE
#  define E_NOINTERFACE ((HRESULT)0x80004002u)
#endif
#ifndef E_POINTER
#  define E_POINTER ((HRESULT)0x80004003u)
#endif
#ifndef E_FAIL
#  define E_FAIL ((HRESULT)0x80004005u)
#endif
#ifndef E_BOUNDS
#  define E_BOUNDS ((HRESULT)0x8000000Bu)
#endif
#ifndef E_INVALIDARG
#  define E_INVALIDARG ((HRESULT)0x80070057u)
#endif
#ifndef E_NOT_FOUND
#  define E_NOT_FOUND ((HRESULT)0x80070490u)
#endif
#ifndef LP_E_FORMAT
#  define LP_E_FORMAT ((HRESULT)0x80041001u)
#endif
#ifndef LP_E_IO
#  define LP_E_IO ((HRESULT)0x80041002u)
#endif

#ifndef GUID_DEFINED
#  define GUID_DEFINED
typedef struct _GUID {
#  if defined(_WIN32)
    unsigned long Data1;
#  else
    uint32_t Data1;
#  endif
    uint16_t Data2;
    uint16_t Data3;
    uint8_t Data4[8];
} GUID;
#endif

#if defined(__cplusplus) && !defined(CINTERFACE)
#  define LP_REFIID const GUID &
#else
#  define LP_REFIID const GUID *
#endif

#if defined(__cplusplus) && !defined(CINTERFACE)
#  if defined(_MSC_VER)
#    define LP_INTERFACE(iid_str) __declspec(uuid(iid_str)) __declspec(novtable)
#  else
#    define LP_INTERFACE(iid_str)
#  endif
#endif

#ifndef __IUnknown_INTERFACE_DEFINED__
#  define __IUnknown_INTERFACE_DEFINED__
#  if defined(__cplusplus) && !defined(CINTERFACE)
struct LP_INTERFACE("00000000-0000-0000-C000-000000000046") IUnknown {
    virtual HRESULT LP_CALL QueryInterface(LP_REFIID riid, void **ppvObject) = 0;
    virtual lp_ulong_t LP_CALL AddRef(void) = 0;
    virtual lp_ulong_t LP_CALL Release(void) = 0;
};
#  else
typedef struct IUnknown IUnknown;
typedef struct IUnknownVtbl {
    HRESULT (LP_CALL *QueryInterface)(IUnknown *This, LP_REFIID riid, void **ppvObject);
    lp_ulong_t (LP_CALL *AddRef)(IUnknown *This);
    lp_ulong_t (LP_CALL *Release)(IUnknown *This);
} IUnknownVtbl;
struct IUnknown {
    const IUnknownVtbl *lpVtbl;
};
#  endif
typedef IUnknown *LPUNKNOWN;
#endif

static const GUID LP_IID_IUnknown = {
    0x00000000u, 0x0000u, 0x0000u, { 0xC0u, 0x00u, 0x00u, 0x00u, 0x00u, 0x00u, 0x00u, 0x46u }
};

static const GUID IID_ILpString = {
    0x8a6d3c14u, 0x9e7bu, 0x4f21u, { 0xb4u, 0xa2u, 0x6du, 0x91u, 0xe3u, 0xc7u, 0x20u, 0x01u }
};

static const GUID IID_ILpLabel = {
    0x8a6d3c14u, 0x9e7bu, 0x4f21u, { 0xb4u, 0xa2u, 0x6du, 0x91u, 0xe3u, 0xc7u, 0x20u, 0x02u }
};

static const GUID IID_ILpPage = {
    0x8a6d3c14u, 0x9e7bu, 0x4f21u, { 0xb4u, 0xa2u, 0x6du, 0x91u, 0xe3u, 0xc7u, 0x20u, 0x03u }
};

static const GUID IID_ILpProject = {
    0x8a6d3c14u, 0x9e7bu, 0x4f21u, { 0xb4u, 0xa2u, 0x6du, 0x91u, 0xe3u, 0xc7u, 0x20u, 0x04u }
};

typedef struct LpStrSlice {
    const uint8_t *ptr;
    size_t len;
} LpStrSlice;

#if defined(__cplusplus) && !defined(CINTERFACE)

struct ILpString;
struct ILpLabel;
struct ILpPage;
struct ILpProject;

struct LP_INTERFACE("8a6d3c14-9e7b-4f21-b4a2-6d91e3c72001") ILpString : public IUnknown {
    virtual size_t LP_CALL byte_len(void) = 0;
    virtual const uint8_t *LP_CALL as_ptr(void) = 0;
    virtual HRESULT LP_CALL as_bytes(const uint8_t **out_ptr, size_t *out_len) = 0;
};

struct LP_INTERFACE("8a6d3c14-9e7b-4f21-b4a2-6d91e3c72002") ILpLabel : public IUnknown {
    virtual double LP_CALL get_x(void) = 0;
    virtual double LP_CALL get_y(void) = 0;
    virtual HRESULT LP_CALL set_position(double x, double y) = 0;
    virtual uint32_t LP_CALL get_category_index(void) = 0;
    virtual HRESULT LP_CALL set_category_index(uint32_t category_index) = 0;
    virtual HRESULT LP_CALL get_translation(ILpString **out_text) = 0;
    virtual HRESULT LP_CALL set_translation(LpStrSlice text) = 0;
    virtual HRESULT LP_CALL get_proofread_text(ILpString **out_text) = 0;
    virtual HRESULT LP_CALL set_proofread_text(LpStrSlice text) = 0;
    virtual bool LP_CALL is_proofread_confirmed(void) = 0;
    virtual HRESULT LP_CALL set_proofread_confirmed(bool confirmed) = 0;
    virtual HRESULT LP_CALL get_effective_text(ILpString **out_text) = 0;
};

struct LP_INTERFACE("8a6d3c14-9e7b-4f21-b4a2-6d91e3c72003") ILpPage : public IUnknown {
    virtual HRESULT LP_CALL get_name(ILpString **out_name) = 0;
    virtual HRESULT LP_CALL set_name(LpStrSlice name) = 0;
    virtual uint32_t LP_CALL label_count(void) = 0;
    virtual HRESULT LP_CALL get_label(uint32_t index, ILpLabel **out_label) = 0;
    virtual HRESULT LP_CALL add_label(
        double x,
        double y,
        uint32_t category_index,
        LpStrSlice translation,
        ILpLabel **out_label) = 0;
    virtual HRESULT LP_CALL insert_label(
        uint32_t index,
        double x,
        double y,
        uint32_t category_index,
        LpStrSlice translation,
        ILpLabel **out_label) = 0;
    virtual HRESULT LP_CALL remove_label(uint32_t index) = 0;
    virtual HRESULT LP_CALL move_label(uint32_t from_index, uint32_t to_index) = 0;
    virtual HRESULT LP_CALL clear_labels(void) = 0;
};

struct LP_INTERFACE("8a6d3c14-9e7b-4f21-b4a2-6d91e3c72004") ILpProject : public IUnknown {
    virtual HRESULT LP_CALL get_comment(ILpString **out_comment) = 0;
    virtual HRESULT LP_CALL set_comment(LpStrSlice comment) = 0;

    virtual uint32_t LP_CALL category_count(void) = 0;
    virtual HRESULT LP_CALL get_category(uint32_t index, ILpString **out_name) = 0;
    virtual HRESULT LP_CALL add_category(LpStrSlice name, uint32_t *out_index) = 0;
    virtual HRESULT LP_CALL rename_category(uint32_t index, LpStrSlice name) = 0;
    virtual HRESULT LP_CALL remove_category(uint32_t index) = 0;
    virtual HRESULT LP_CALL clear_categories(void) = 0;

    virtual uint32_t LP_CALL page_count(void) = 0;
    virtual HRESULT LP_CALL get_page(uint32_t index, ILpPage **out_page) = 0;
    virtual HRESULT LP_CALL find_page_by_name(LpStrSlice name, ILpPage **out_page) = 0;
    virtual HRESULT LP_CALL add_page(LpStrSlice name, ILpPage **out_page) = 0;
    virtual HRESULT LP_CALL insert_page(uint32_t index, LpStrSlice name, ILpPage **out_page) = 0;
    virtual HRESULT LP_CALL rename_page(uint32_t index, LpStrSlice name) = 0;
    virtual HRESULT LP_CALL remove_page(uint32_t index) = 0;
    virtual HRESULT LP_CALL move_page(uint32_t from_index, uint32_t to_index) = 0;
    virtual HRESULT LP_CALL clear_pages(void) = 0;

    virtual HRESULT LP_CALL export_lp_text(ILpString **out_text) = 0;
    virtual HRESULT LP_CALL export_lp_file(LpStrSlice path) = 0;

    virtual HRESULT LP_CALL export_json(ILpString **out_json) = 0;
    virtual HRESULT LP_CALL save_json_file(LpStrSlice path) = 0;
};

#else

typedef struct ILpString ILpString;
typedef struct ILpLabel ILpLabel;
typedef struct ILpPage ILpPage;
typedef struct ILpProject ILpProject;

typedef struct ILpStringVtbl {
    HRESULT (LP_CALL *QueryInterface)(ILpString *This, LP_REFIID riid, void **ppvObject);
    lp_ulong_t (LP_CALL *AddRef)(ILpString *This);
    lp_ulong_t (LP_CALL *Release)(ILpString *This);

    size_t (LP_CALL *byte_len)(ILpString *This);
    const uint8_t *(LP_CALL *as_ptr)(ILpString *This);
    HRESULT (LP_CALL *as_bytes)(ILpString *This, const uint8_t **out_ptr, size_t *out_len);
} ILpStringVtbl;

struct ILpString {
    const ILpStringVtbl *lpVtbl;
};

typedef struct ILpLabelVtbl {
    HRESULT (LP_CALL *QueryInterface)(ILpLabel *This, LP_REFIID riid, void **ppvObject);
    lp_ulong_t (LP_CALL *AddRef)(ILpLabel *This);
    lp_ulong_t (LP_CALL *Release)(ILpLabel *This);

    double (LP_CALL *get_x)(ILpLabel *This);
    double (LP_CALL *get_y)(ILpLabel *This);
    HRESULT (LP_CALL *set_position)(ILpLabel *This, double x, double y);
    uint32_t (LP_CALL *get_category_index)(ILpLabel *This);
    HRESULT (LP_CALL *set_category_index)(ILpLabel *This, uint32_t category_index);
    HRESULT (LP_CALL *get_translation)(ILpLabel *This, ILpString **out_text);
    HRESULT (LP_CALL *set_translation)(ILpLabel *This, LpStrSlice text);
    HRESULT (LP_CALL *get_proofread_text)(ILpLabel *This, ILpString **out_text);
    HRESULT (LP_CALL *set_proofread_text)(ILpLabel *This, LpStrSlice text);
    bool (LP_CALL *is_proofread_confirmed)(ILpLabel *This);
    HRESULT (LP_CALL *set_proofread_confirmed)(ILpLabel *This, bool confirmed);
    HRESULT (LP_CALL *get_effective_text)(ILpLabel *This, ILpString **out_text);
} ILpLabelVtbl;

struct ILpLabel {
    const ILpLabelVtbl *lpVtbl;
};

typedef struct ILpPageVtbl {
    HRESULT (LP_CALL *QueryInterface)(ILpPage *This, LP_REFIID riid, void **ppvObject);
    lp_ulong_t (LP_CALL *AddRef)(ILpPage *This);
    lp_ulong_t (LP_CALL *Release)(ILpPage *This);

    HRESULT (LP_CALL *get_name)(ILpPage *This, ILpString **out_name);
    HRESULT (LP_CALL *set_name)(ILpPage *This, LpStrSlice name);
    uint32_t (LP_CALL *label_count)(ILpPage *This);
    HRESULT (LP_CALL *get_label)(ILpPage *This, uint32_t index, ILpLabel **out_label);
    HRESULT (LP_CALL *add_label)(
        ILpPage *This,
        double x,
        double y,
        uint32_t category_index,
        LpStrSlice translation,
        ILpLabel **out_label);
    HRESULT (LP_CALL *insert_label)(
        ILpPage *This,
        uint32_t index,
        double x,
        double y,
        uint32_t category_index,
        LpStrSlice translation,
        ILpLabel **out_label);
    HRESULT (LP_CALL *remove_label)(ILpPage *This, uint32_t index);
    HRESULT (LP_CALL *move_label)(ILpPage *This, uint32_t from_index, uint32_t to_index);
    HRESULT (LP_CALL *clear_labels)(ILpPage *This);
} ILpPageVtbl;

struct ILpPage {
    const ILpPageVtbl *lpVtbl;
};

typedef struct ILpProjectVtbl {
    HRESULT (LP_CALL *QueryInterface)(ILpProject *This, LP_REFIID riid, void **ppvObject);
    lp_ulong_t (LP_CALL *AddRef)(ILpProject *This);
    lp_ulong_t (LP_CALL *Release)(ILpProject *This);

    HRESULT (LP_CALL *get_comment)(ILpProject *This, ILpString **out_comment);
    HRESULT (LP_CALL *set_comment)(ILpProject *This, LpStrSlice comment);

    uint32_t (LP_CALL *category_count)(ILpProject *This);
    HRESULT (LP_CALL *get_category)(ILpProject *This, uint32_t index, ILpString **out_name);
    HRESULT (LP_CALL *add_category)(ILpProject *This, LpStrSlice name, uint32_t *out_index);
    HRESULT (LP_CALL *rename_category)(ILpProject *This, uint32_t index, LpStrSlice name);
    HRESULT (LP_CALL *remove_category)(ILpProject *This, uint32_t index);
    HRESULT (LP_CALL *clear_categories)(ILpProject *This);

    uint32_t (LP_CALL *page_count)(ILpProject *This);
    HRESULT (LP_CALL *get_page)(ILpProject *This, uint32_t index, ILpPage **out_page);
    HRESULT (LP_CALL *find_page_by_name)(ILpProject *This, LpStrSlice name, ILpPage **out_page);
    HRESULT (LP_CALL *add_page)(ILpProject *This, LpStrSlice name, ILpPage **out_page);
    HRESULT (LP_CALL *insert_page)(
        ILpProject *This,
        uint32_t index,
        LpStrSlice name,
        ILpPage **out_page);
    HRESULT (LP_CALL *rename_page)(ILpProject *This, uint32_t index, LpStrSlice name);
    HRESULT (LP_CALL *remove_page)(ILpProject *This, uint32_t index);
    HRESULT (LP_CALL *move_page)(ILpProject *This, uint32_t from_index, uint32_t to_index);
    HRESULT (LP_CALL *clear_pages)(ILpProject *This);

    HRESULT (LP_CALL *export_lp_text)(ILpProject *This, ILpString **out_text);
    HRESULT (LP_CALL *export_lp_file)(ILpProject *This, LpStrSlice path);

    HRESULT (LP_CALL *export_json)(ILpProject *This, ILpString **out_json);
    HRESULT (LP_CALL *save_json_file)(ILpProject *This, LpStrSlice path);
} ILpProjectVtbl;

struct ILpProject {
    const ILpProjectVtbl *lpVtbl;
};

#define ILpString_QueryInterface(This, riid, ppvObject) ((This)->lpVtbl->QueryInterface(This, riid, ppvObject))
#define ILpString_AddRef(This) ((This)->lpVtbl->AddRef(This))
#define ILpString_Release(This) ((This)->lpVtbl->Release(This))
#define ILpString_byte_len(This) ((This)->lpVtbl->byte_len(This))
#define ILpString_as_ptr(This) ((This)->lpVtbl->as_ptr(This))
#define ILpString_as_bytes(This, out_ptr, out_len) ((This)->lpVtbl->as_bytes(This, out_ptr, out_len))

#define ILpLabel_QueryInterface(This, riid, ppvObject) ((This)->lpVtbl->QueryInterface(This, riid, ppvObject))
#define ILpLabel_AddRef(This) ((This)->lpVtbl->AddRef(This))
#define ILpLabel_Release(This) ((This)->lpVtbl->Release(This))
#define ILpLabel_get_x(This) ((This)->lpVtbl->get_x(This))
#define ILpLabel_get_y(This) ((This)->lpVtbl->get_y(This))
#define ILpLabel_set_position(This, x, y) ((This)->lpVtbl->set_position(This, x, y))
#define ILpLabel_get_category_index(This) ((This)->lpVtbl->get_category_index(This))
#define ILpLabel_set_category_index(This, category_index) ((This)->lpVtbl->set_category_index(This, category_index))
#define ILpLabel_get_translation(This, out_text) ((This)->lpVtbl->get_translation(This, out_text))
#define ILpLabel_set_translation(This, text) ((This)->lpVtbl->set_translation(This, text))
#define ILpLabel_get_proofread_text(This, out_text) ((This)->lpVtbl->get_proofread_text(This, out_text))
#define ILpLabel_set_proofread_text(This, text) ((This)->lpVtbl->set_proofread_text(This, text))
#define ILpLabel_is_proofread_confirmed(This) ((This)->lpVtbl->is_proofread_confirmed(This))
#define ILpLabel_set_proofread_confirmed(This, confirmed) ((This)->lpVtbl->set_proofread_confirmed(This, confirmed))
#define ILpLabel_get_effective_text(This, out_text) ((This)->lpVtbl->get_effective_text(This, out_text))

#define ILpPage_QueryInterface(This, riid, ppvObject) ((This)->lpVtbl->QueryInterface(This, riid, ppvObject))
#define ILpPage_AddRef(This) ((This)->lpVtbl->AddRef(This))
#define ILpPage_Release(This) ((This)->lpVtbl->Release(This))
#define ILpPage_get_name(This, out_name) ((This)->lpVtbl->get_name(This, out_name))
#define ILpPage_set_name(This, name) ((This)->lpVtbl->set_name(This, name))
#define ILpPage_label_count(This) ((This)->lpVtbl->label_count(This))
#define ILpPage_get_label(This, index, out_label) ((This)->lpVtbl->get_label(This, index, out_label))
#define ILpPage_add_label(This, x, y, category_index, translation, out_label) \
    ((This)->lpVtbl->add_label(This, x, y, category_index, translation, out_label))
#define ILpPage_insert_label(This, index, x, y, category_index, translation, out_label) \
    ((This)->lpVtbl->insert_label(This, index, x, y, category_index, translation, out_label))
#define ILpPage_remove_label(This, index) ((This)->lpVtbl->remove_label(This, index))
#define ILpPage_move_label(This, from_index, to_index) ((This)->lpVtbl->move_label(This, from_index, to_index))
#define ILpPage_clear_labels(This) ((This)->lpVtbl->clear_labels(This))

#define ILpProject_QueryInterface(This, riid, ppvObject) ((This)->lpVtbl->QueryInterface(This, riid, ppvObject))
#define ILpProject_AddRef(This) ((This)->lpVtbl->AddRef(This))
#define ILpProject_Release(This) ((This)->lpVtbl->Release(This))
#define ILpProject_get_comment(This, out_comment) ((This)->lpVtbl->get_comment(This, out_comment))
#define ILpProject_set_comment(This, comment) ((This)->lpVtbl->set_comment(This, comment))
#define ILpProject_category_count(This) ((This)->lpVtbl->category_count(This))
#define ILpProject_get_category(This, index, out_name) ((This)->lpVtbl->get_category(This, index, out_name))
#define ILpProject_add_category(This, name, out_index) ((This)->lpVtbl->add_category(This, name, out_index))
#define ILpProject_rename_category(This, index, name) ((This)->lpVtbl->rename_category(This, index, name))
#define ILpProject_remove_category(This, index) ((This)->lpVtbl->remove_category(This, index))
#define ILpProject_clear_categories(This) ((This)->lpVtbl->clear_categories(This))
#define ILpProject_page_count(This) ((This)->lpVtbl->page_count(This))
#define ILpProject_get_page(This, index, out_page) ((This)->lpVtbl->get_page(This, index, out_page))
#define ILpProject_find_page_by_name(This, name, out_page) ((This)->lpVtbl->find_page_by_name(This, name, out_page))
#define ILpProject_add_page(This, name, out_page) ((This)->lpVtbl->add_page(This, name, out_page))
#define ILpProject_insert_page(This, index, name, out_page) ((This)->lpVtbl->insert_page(This, index, name, out_page))
#define ILpProject_rename_page(This, index, name) ((This)->lpVtbl->rename_page(This, index, name))
#define ILpProject_remove_page(This, index) ((This)->lpVtbl->remove_page(This, index))
#define ILpProject_move_page(This, from_index, to_index) ((This)->lpVtbl->move_page(This, from_index, to_index))
#define ILpProject_clear_pages(This) ((This)->lpVtbl->clear_pages(This))
#define ILpProject_export_lp_text(This, out_text) ((This)->lpVtbl->export_lp_text(This, out_text))
#define ILpProject_export_lp_file(This, path) ((This)->lpVtbl->export_lp_file(This, path))
#define ILpProject_export_json(This, out_json) ((This)->lpVtbl->export_json(This, out_json))
#define ILpProject_save_json_file(This, path) ((This)->lpVtbl->save_json_file(This, path))

#endif

#ifdef __cplusplus
extern "C" {
#endif

LP_API HRESULT LP_CALL lp_string_create(LpStrSlice slice, ILpString **out_string);
LP_API HRESULT LP_CALL lp_project_create(ILpProject **out_project);
LP_API HRESULT LP_CALL lp_project_import_lp_text(LpStrSlice text, ILpProject **out_project);
LP_API HRESULT LP_CALL lp_project_import_lp_file(LpStrSlice path, ILpProject **out_project);
LP_API HRESULT LP_CALL lp_project_load_json(LpStrSlice json_text, ILpProject **out_project);
LP_API HRESULT LP_CALL lp_project_load_json_file(LpStrSlice path, ILpProject **out_project);

#ifdef __cplusplus
}
#endif

#endif
