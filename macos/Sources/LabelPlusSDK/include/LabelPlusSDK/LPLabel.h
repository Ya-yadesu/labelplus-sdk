#import <Foundation/Foundation.h>
#import <LabelPlusSDK/LPError.h>

NS_ASSUME_NONNULL_BEGIN

NS_SWIFT_SENDABLE
@interface LPLabel : NSObject

- (instancetype)init NS_UNAVAILABLE;
+ (instancetype)new NS_UNAVAILABLE;

@property (nonatomic, readonly) double x;
@property (nonatomic, readonly) double y;
@property (nonatomic, readonly) uint32_t categoryIndex;
@property (nonatomic, copy, readonly) NSString *translation;
@property (nonatomic, copy, readonly) NSString *proofreadText;
@property (nonatomic, readonly, getter=isProofreadConfirmed) BOOL proofreadConfirmed;
@property (nonatomic, copy, readonly) NSString *effectiveText;

- (BOOL)setPositionWithX:(double)x
                       y:(double)y
                   error:(NSError * _Nullable * _Nullable)error
    NS_SWIFT_NAME(setPosition(x:y:));

- (BOOL)setCategoryIndex:(uint32_t)categoryIndex
                   error:(NSError * _Nullable * _Nullable)error
    NS_SWIFT_NAME(setCategoryIndex(_:));

- (BOOL)setTranslation:(NSString *)text
                 error:(NSError * _Nullable * _Nullable)error
    NS_SWIFT_NAME(setTranslation(_:));

- (BOOL)setProofreadText:(NSString *)text
                   error:(NSError * _Nullable * _Nullable)error
    NS_SWIFT_NAME(setProofreadText(_:));

- (BOOL)setProofreadConfirmed:(BOOL)confirmed
                        error:(NSError * _Nullable * _Nullable)error
    NS_SWIFT_NAME(setProofreadConfirmed(_:));

@end

NS_ASSUME_NONNULL_END
