#import "LPInternal.h"

@implementation LPPage {
    lp_detail::ComPtr<ILpPage> _raw;
}

- (instancetype)initWithRawPage:(ILpPage *)raw {
    self = [super init];
    if (self == nil) {
        if (raw != nullptr) {
            raw->Release();
        }
        return nil;
    }
    _raw = lp_detail::ComPtr<ILpPage>(raw);
    return self;
}

- (NSString *)name {
    lp_detail::ComPtr<ILpString> name;
    if (FAILED(_raw->get_name(name.put()))) {
        return @"";
    }
    return lp_detail::NSStringFromLpString(name.get());
}

- (uint32_t)labelCount {
    return _raw->label_count();
}

- (BOOL)setName:(NSString *)name error:(NSError * _Nullable * _Nullable)error {
    lp_detail::ScopedUtf8Slice utf8(name);
    if (!utf8.valid) {
        return LPCheckHResult(E_INVALIDARG, error);
    }
    return LPCheckHResult(_raw->set_name(utf8.slice), error);
}

- (nullable LPLabel *)labelAtIndex:(uint32_t)index error:(NSError * _Nullable * _Nullable)error {
    lp_detail::ComPtr<ILpLabel> label;
    if (!LPCheckHResult(_raw->get_label(index, label.put()), error)) {
        return nil;
    }
    return [[LPLabel alloc] initWithRawLabel:label.detach()];
}

- (nullable LPLabel *)addLabelWithX:(double)x
                                  y:(double)y
                      categoryIndex:(uint32_t)categoryIndex
                        translation:(NSString *)translation
                              error:(NSError * _Nullable * _Nullable)error {
    lp_detail::ScopedUtf8Slice utf8(translation);
    if (!utf8.valid) {
        LPCheckHResult(E_INVALIDARG, error);
        return nil;
    }
    lp_detail::ComPtr<ILpLabel> label;
    if (!LPCheckHResult(_raw->add_label(x, y, categoryIndex, utf8.slice, label.put()), error)) {
        return nil;
    }
    return [[LPLabel alloc] initWithRawLabel:label.detach()];
}

- (nullable LPLabel *)insertLabelAtIndex:(uint32_t)index
                                       x:(double)x
                                       y:(double)y
                           categoryIndex:(uint32_t)categoryIndex
                             translation:(NSString *)translation
                                   error:(NSError * _Nullable * _Nullable)error {
    lp_detail::ScopedUtf8Slice utf8(translation);
    if (!utf8.valid) {
        LPCheckHResult(E_INVALIDARG, error);
        return nil;
    }
    lp_detail::ComPtr<ILpLabel> label;
    if (!LPCheckHResult(
            _raw->insert_label(index, x, y, categoryIndex, utf8.slice, label.put()),
            error)) {
        return nil;
    }
    return [[LPLabel alloc] initWithRawLabel:label.detach()];
}

- (BOOL)removeLabelAtIndex:(uint32_t)index error:(NSError * _Nullable * _Nullable)error {
    return LPCheckHResult(_raw->remove_label(index), error);
}

- (BOOL)moveLabelFromIndex:(uint32_t)fromIndex
                   toIndex:(uint32_t)toIndex
                     error:(NSError * _Nullable * _Nullable)error {
    return LPCheckHResult(_raw->move_label(fromIndex, toIndex), error);
}

- (BOOL)clearLabelsAndReturnError:(NSError * _Nullable * _Nullable)error {
    return LPCheckHResult(_raw->clear_labels(), error);
}

@end
