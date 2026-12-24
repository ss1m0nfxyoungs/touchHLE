/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */
//! `NSOperation` and `NSOperationQueue`, minimal version: operations run
//! immediately on the calling thread.

use super::NSInteger;
use crate::objc::{id, msg, objc_classes, ClassExports};

pub const CLASSES: ClassExports = objc_classes! {

(env, this, _cmd);

@implementation NSOperation: NSObject

- (())start {
    () = msg![env; this main];
}

- (())main {
}

- (bool)isCancelled {
    false
}

@end

@implementation NSOperationQueue: NSObject

- (())addOperation:(id)operation {
    () = msg![env; operation start];
}

- (())setMaxConcurrentOperationCount:(NSInteger)_count {
}

@end

};
