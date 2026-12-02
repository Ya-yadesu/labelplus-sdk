#import <Foundation/Foundation.h>
#import <LabelPlusSDK/LPError.h>

@class LPPage;

NS_ASSUME_NONNULL_BEGIN

NS_SWIFT_SENDABLE
@interface LPProject : NSObject

- (instancetype)init NS_DESIGNATED_INITIALIZER;

- (nullable instancetype)initWithLPText:(NSString *)text
                                  error:(NSError * _Nullable * _Nullable)error
    NS_DESIGNATED_INITIALIZER
    NS_SWIFT_NAME(init(lpText:));

- (nullable instancetype)initWithLPFileAtPath:(NSString *)path
                                        error:(NSError * _Nullable * _Nullable)error
    NS_DESIGNATED_INITIALIZER
    NS_SWIFT_NAME(init(lpFileAtPath:));

- (nullable instancetype)initWithJSON:(NSString *)jsonText
                                error:(NSError * _Nullable * _Nullable)error
    NS_DESIGNATED_INITIALIZER
    NS_SWIFT_NAME(init(json:));

- (nullable instancetype)initWithJSONFileAtPath:(NSString *)path
                                          error:(NSError * _Nullable * _Nullable)error
    NS_DESIGNATED_INITIALIZER
    NS_SWIFT_NAME(init(jsonFileAtPath:));

@property (nonatomic, copy, readonly) NSString *comment;
@property (nonatomic, readonly) uint32_t categoryCount;
@property (nonatomic, readonly) uint32_t pageCount;

- (BOOL)setComment:(NSString *)comment
             error:(NSError * _Nullable * _Nullable)error
    NS_SWIFT_NAME(setComment(_:));

- (nullable NSString *)categoryAtIndex:(uint32_t)index
                                 error:(NSError * _Nullable * _Nullable)error
    NS_SWIFT_NAME(category(at:));

- (nullable NSNumber *)addCategoryWithName:(NSString *)name
                                     error:(NSError * _Nullable * _Nullable)error
    NS_SWIFT_NAME(addCategory(_:));

- (BOOL)renameCategoryAtIndex:(uint32_t)index
                       toName:(NSString *)name
                        error:(NSError * _Nullable * _Nullable)error
    NS_SWIFT_NAME(renameCategory(at:to:));

- (BOOL)removeCategoryAtIndex:(uint32_t)index
                        error:(NSError * _Nullable * _Nullable)error
    NS_SWIFT_NAME(removeCategory(at:));

- (BOOL)clearCategoriesAndReturnError:(NSError * _Nullable * _Nullable)error
    NS_SWIFT_NAME(clearCategories());

- (nullable LPPage *)pageAtIndex:(uint32_t)index
                           error:(NSError * _Nullable * _Nullable)error
    NS_SWIFT_NAME(page(at:));

- (nullable LPPage *)findPageWithName:(NSString *)name
                                error:(NSError * _Nullable * _Nullable)error
    NS_SWIFT_NAME(findPage(named:));

- (nullable LPPage *)addPageWithName:(NSString *)name
                               error:(NSError * _Nullable * _Nullable)error
    NS_SWIFT_NAME(addPage(named:));

- (nullable LPPage *)insertPageAtIndex:(uint32_t)index
                                  name:(NSString *)name
                                 error:(NSError * _Nullable * _Nullable)error
    NS_SWIFT_NAME(insertPage(at:named:));

- (BOOL)renamePageAtIndex:(uint32_t)index
                   toName:(NSString *)name
                    error:(NSError * _Nullable * _Nullable)error
    NS_SWIFT_NAME(renamePage(at:to:));

- (BOOL)removePageAtIndex:(uint32_t)index
                    error:(NSError * _Nullable * _Nullable)error
    NS_SWIFT_NAME(removePage(at:));

- (BOOL)movePageFromIndex:(uint32_t)fromIndex
                  toIndex:(uint32_t)toIndex
                    error:(NSError * _Nullable * _Nullable)error
    NS_SWIFT_NAME(movePage(from:to:));

- (BOOL)clearPagesAndReturnError:(NSError * _Nullable * _Nullable)error
    NS_SWIFT_NAME(clearPages());

- (nullable NSString *)exportLPTextAndReturnError:(NSError * _Nullable * _Nullable)error
    NS_SWIFT_NAME(exportLPText());

- (BOOL)exportLPFileAtPath:(NSString *)path
                     error:(NSError * _Nullable * _Nullable)error
    NS_SWIFT_NAME(exportLPFile(toPath:));

- (nullable NSString *)exportJSONAndReturnError:(NSError * _Nullable * _Nullable)error
    NS_SWIFT_NAME(exportJSON());

- (BOOL)saveJSONFileAtPath:(NSString *)path
                     error:(NSError * _Nullable * _Nullable)error
    NS_SWIFT_NAME(saveJSONFile(toPath:));

@end

NS_ASSUME_NONNULL_END
