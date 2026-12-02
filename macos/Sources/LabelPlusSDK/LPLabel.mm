#import "LPInternal.h"

@implementation LPLabel {
    lp_detail::ComPtr<ILpLabel> _raw;
}

- (instancetype)initWithRawLabel:(ILpLabel *)raw {
    self = [super init];
    if (self == nil) {
        if (raw != nullptr) {
            raw->Release();
        }
        return nil;
    }
    _raw = lp_detail::ComPtr<ILpLabel>(raw);
    return self;
}

- (double)x {
    return _raw->get_x();
}

- (double)y {
    return _raw->get_y();
}

- (uint32_t)categoryIndex {
    return _raw->get_category_index();
}

- (NSString *)translation {
    lp_detail::ComPtr<ILpString> text;
    if (FAILED(_raw->get_translation(text.put()))) {
        return @"";
    }
    return lp_detail::NSStringFromLpString(text.get());
}

- (NSString *)proofreadText {
    lp_detail::ComPtr<ILpString> text;
    if (FAILED(_raw->get_proofread_text(text.put()))) {
        return @"";
    }
    return lp_detail::NSStringFromLpString(text.get());
}

- (BOOL)isProofreadConfirmed {
    return _raw->is_proofread_confirmed() ? YES : NO;
}

- (NSString *)effectiveText {
    lp_detail::ComPtr<ILpString> text;
    if (FAILED(_raw->get_effective_text(text.put()))) {
        return @"";
    }
    return lp_detail::NSStringFromLpString(text.get());
}

- (BOOL)setPositionWithX:(double)x y:(double)y error:(NSError * _Nullable * _Nullable)error {
    return LPCheckHResult(_raw->set_position(x, y), error);
}

- (BOOL)setCategoryIndex:(uint32_t)categoryIndex error:(NSError * _Nullable * _Nullable)error {
    return LPCheckHResult(_raw->set_category_index(categoryIndex), error);
}

- (BOOL)setTranslation:(NSString *)text error:(NSError * _Nullable * _Nullable)error {
    lp_detail::ScopedUtf8Slice utf8(text);
    if (!utf8.valid) {
        return LPCheckHResult(E_INVALIDARG, error);
    }
    return LPCheckHResult(_raw->set_translation(utf8.slice), error);
}

- (BOOL)setProofreadText:(NSString *)text error:(NSError * _Nullable * _Nullable)error {
    lp_detail::ScopedUtf8Slice utf8(text);
    if (!utf8.valid) {
        return LPCheckHResult(E_INVALIDARG, error);
    }
    return LPCheckHResult(_raw->set_proofread_text(utf8.slice), error);
}

- (BOOL)setProofreadConfirmed:(BOOL)confirmed error:(NSError * _Nullable * _Nullable)error {
    return LPCheckHResult(_raw->set_proofread_confirmed(confirmed ? true : false), error);
}

@end
