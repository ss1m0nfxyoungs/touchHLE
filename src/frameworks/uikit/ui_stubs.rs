/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */
//! Placeholder classes: enough to load nib files, nothing is drawn.

use super::ui_view::ui_control::UIControlEvents;
use crate::objc::{id, objc_classes, ClassExports, SEL};

pub const CLASSES: ClassExports = objc_classes! {

(env, this, _cmd);

@implementation UITextSelectionView: UIView
@end

@implementation UIToolbar: UIView
@end

@implementation UIBarButtonItem: NSObject

- (id)initWithCoder:(id)_coder {
    this
}

- (())addTarget:(id)_target
         action:(SEL)_action
forControlEvents:(UIControlEvents)_events {
}

- (())setEnabled:(bool)_enabled {
}

@end

};
