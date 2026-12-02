#import <Foundation/Foundation.h>
#import <LabelPlusSDK/LPError.h>

@class LPLabel;

NS_ASSUME_NONNULL_BEGIN

NS_SWIFT_SENDABLE
@interface LPPage : NSObject

- (instancetype)init NS_UNAVAILABLE;
+ (instancetype)new NS_UNAVAILABLE;

@property (nonatomic, copy, readonly) NSString *name;
@property (nonatomic, readonly) uint32_t labelCount;

- (BOOL)setName:(NSString *)name
          error:(NSError * _Nullable * _Nullable)error
    NS_SWIFT_NAME(setName(_:));

- (nullable LPLabel *)labelAtIndex:(uint32_t)index
                             error:(NSError * _Nullable * _Nullable)error
    NS_SWIFT_NAME(label(at:));

- (nullable LPLabel *)addLabelWithX:(double)x
                                  y:(double)y
                      categoryIndex:(uint32_t)categoryIndex
                        translation:(NSString *)translation
                              error:(NSError * _Nullable * _Nullable)error
    NS_SWIFT_NAME(addLabel(x:y:categoryIndex:translation:));

- (nullable LPLabel *)insertLabelAtIndex:(uint32_t)index
                                       x:(double)x
                                       y:(double)y
                           categoryIndex:(uint32_t)categoryIndex
                             translation:(NSString *)translation
                                   error:(NSError * _Nullable * _Nullable)error
    NS_SWIFT_NAME(insertLabel(at:x:y:categoryIndex:translation:));

- (BOOL)removeLabelAtIndex:(uint32_t)index
                     error:(NSError * _Nullable * _Nullable)error
    NS_SWIFT_NAME(removeLabel(at:));

- (BOOL)moveLabelFromIndex:(uint32_t)fromIndex
                   toIndex:(uint32_t)toIndex
                     error:(NSError * _Nullable * _Nullable)error
    NS_SWIFT_NAME(moveLabel(from:to:));

- (BOOL)clearLabelsAndReturnError:(NSError * _Nullable * _Nullable)error
    NS_SWIFT_NAME(clearLabels());

@end

NS_ASSUME_NONNULL_END
