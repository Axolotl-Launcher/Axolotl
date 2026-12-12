// SPDX-FileCopyrightText: 2026 Axolotl Team
// SPDX-License-Identifier: GPL-3.0-only

use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
    ptr::NonNull,
    rc::Rc,
};

use block2::RcBlock;
use objc2::{
    MainThreadMarker,
    rc::Retained,
    runtime::{AnyObject, ProtocolObject},
};
use objc2_app_kit::{
    NSButton, NSView, NSViewFrameDidChangeNotification, NSWindow,
    NSWindowButton, NSWindowDidBecomeKeyNotification,
    NSWindowDidChangeBackingPropertiesNotification,
    NSWindowDidChangeScreenNotification, NSWindowDidEndLiveResizeNotification,
    NSWindowDidEnterFullScreenNotification,
    NSWindowDidExitFullScreenNotification, NSWindowDidExposeNotification,
    NSWindowDidMoveNotification, NSWindowDidResizeNotification,
    NSWindowDidUpdateNotification, NSWindowStyleMask,
    NSWindowWillCloseNotification, NSWindowWillEnterFullScreenNotification,
    NSWindowWillExitFullScreenNotification,
};
use objc2_foundation::{
    NSArray, NSNotification, NSNotificationCenter, NSNotificationName,
    NSObjectProtocol, NSOperationQueue, NSPoint, NSRect, NSRunLoop,
    NSRunLoopCommonModes, NSSize, NSTimer,
};
use serde::Deserialize;
use tauri::WebviewWindow;

type ObserverToken = Retained<ProtocolObject<dyn NSObjectProtocol>>;

thread_local! {
    static CONTROLLERS: RefCell<HashMap<usize, Rc<TrafficLightController>>> =
        RefCell::new(HashMap::new());
}

#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DomAnchorRect {
    x: f64,
    y: f64,
    width: f64,
    height: f64,
    viewport_width: f64,
    viewport_height: f64,
}

impl DomAnchorRect {
    fn is_valid(self) -> bool {
        [
            self.x,
            self.y,
            self.width,
            self.height,
            self.viewport_width,
            self.viewport_height,
        ]
        .into_iter()
        .all(f64::is_finite)
            && self.width > 0.0
            && self.height > 0.0
            && self.viewport_width > 0.0
            && self.viewport_height > 0.0
    }
}

struct ObservedButton {
    button: Retained<NSButton>,
    previously_posted_frame_changes: bool,
    token: ObserverToken,
}

struct ButtonSnapshot {
    button: Retained<NSButton>,
    superview: Retained<NSView>,
    frame_in_window: NSRect,
}

struct FrameAdjustment {
    view: Retained<NSView>,
    superview: Retained<NSView>,
    parent_height: f64,
    before: NSRect,
    applied: NSRect,
}

impl FrameAdjustment {
    fn original_frame(&self, view: &NSView, superview: &NSView) -> NSRect {
        let current = view.frame();
        if std::ptr::eq(view, &*self.view)
            && std::ptr::eq(superview, &*self.superview)
        {
            restore_owned_vertical_frame(
                current,
                self.before,
                self.applied,
                superview.bounds().size.height - self.parent_height,
            )
        } else {
            current
        }
    }

    fn apply(
        view: Retained<NSView>,
        superview: Retained<NSView>,
        before: NSRect,
        target: NSRect,
    ) -> Option<Self> {
        let current = view.frame();
        let mut applied = current;
        applied.origin.y = target.origin.y;
        applied.size.height = target.size.height;
        if current != applied {
            view.setFrame(applied);
        }
        (before.origin.y != applied.origin.y
            || before.size.height != applied.size.height)
            .then(|| Self {
                view,
                parent_height: superview.bounds().size.height,
                superview,
                before,
                applied,
            })
    }

    fn restore(self, window: &NSWindow) {
        if let Some(superview) = unsafe { self.view.superview() }
            && self
                .view
                .window()
                .is_some_and(|current| std::ptr::eq(&*current, window))
        {
            let original = self.original_frame(&self.view, &superview);
            if self.view.frame() != original {
                self.view.setFrame(original);
            }
        }
    }
}

#[derive(Default)]
struct TitlebarAdjustments {
    container: Option<FrameAdjustment>,
    buttons: Vec<FrameAdjustment>,
}

impl TitlebarAdjustments {
    fn restore_buttons(&mut self, window: &NSWindow) {
        for adjustment in self.buttons.drain(..) {
            adjustment.restore(window);
        }
    }
}

struct TrafficLightController {
    key: usize,
    window: Retained<NSWindow>,
    webview: RefCell<Retained<NSView>>,
    anchor: Cell<Option<DomAnchorRect>>,
    scheduled: Cell<bool>,
    repositioning: Cell<bool>,
    fullscreen_transition: RefCell<Option<Retained<NSTimer>>>,
    adjustments: RefCell<TitlebarAdjustments>,
    closed: Cell<bool>,
    window_observers: RefCell<Vec<ObserverToken>>,
    button_observers: RefCell<Vec<ObservedButton>>,
}

impl TrafficLightController {
    fn new(
        key: usize,
        window: Retained<NSWindow>,
        webview: Retained<NSView>,
    ) -> Rc<Self> {
        let controller = Rc::new(Self {
            key,
            window,
            webview: RefCell::new(webview),
            anchor: Cell::new(None),
            scheduled: Cell::new(false),
            repositioning: Cell::new(false),
            fullscreen_transition: RefCell::new(None),
            adjustments: RefCell::new(TitlebarAdjustments::default()),
            closed: Cell::new(false),
            window_observers: RefCell::new(Vec::new()),
            button_observers: RefCell::new(Vec::new()),
        });
        controller.install_window_observers();
        controller
    }

    fn install_window_observers(self: &Rc<Self>) {
        let notification_names = unsafe {
            [
                NSWindowDidResizeNotification,
                NSWindowDidEndLiveResizeNotification,
                NSWindowDidMoveNotification,
                NSWindowDidBecomeKeyNotification,
                NSWindowDidChangeScreenNotification,
                NSWindowDidChangeBackingPropertiesNotification,
                NSWindowDidExposeNotification,
                NSWindowDidUpdateNotification,
            ]
        };
        for name in notification_names {
            self.observe_window(name, Self::schedule_reposition);
        }
        unsafe {
            for name in [
                NSWindowWillEnterFullScreenNotification,
                NSWindowWillExitFullScreenNotification,
            ] {
                self.observe_window(name, Self::begin_fullscreen_transition);
            }
            for name in [
                NSWindowDidEnterFullScreenNotification,
                NSWindowDidExitFullScreenNotification,
            ] {
                self.observe_window(name, Self::end_fullscreen_transition);
            }
        }

        let key = self.key;
        let block =
            RcBlock::new(move |_notification: NonNull<NSNotification>| {
                let controller = CONTROLLERS
                    .with(|controllers| controllers.borrow_mut().remove(&key));
                if let Some(controller) = controller {
                    controller.cleanup();
                }
            });
        let token = unsafe {
            NSNotificationCenter::defaultCenter()
                .addObserverForName_object_queue_usingBlock(
                    Some(NSWindowWillCloseNotification),
                    Some(&self.window),
                    Some(&NSOperationQueue::mainQueue()),
                    &block,
                )
        };
        self.window_observers.borrow_mut().push(token);
    }

    fn observe_window(&self, name: &NSNotificationName, action: fn(&Rc<Self>)) {
        let key = self.key;
        let block = RcBlock::new(move |_: NonNull<NSNotification>| {
            with_controller(key, action)
        });
        let token = unsafe {
            NSNotificationCenter::defaultCenter()
                .addObserverForName_object_queue_usingBlock(
                    Some(name),
                    Some(&self.window),
                    Some(&NSOperationQueue::mainQueue()),
                    &block,
                )
        };
        self.window_observers.borrow_mut().push(token);
    }

    fn begin_fullscreen_transition(self: &Rc<Self>) {
        let key = self.key;
        let block = RcBlock::new(move |_: NonNull<NSTimer>| {
            with_controller(key, Self::end_fullscreen_transition);
        });
        // Failed transitions are delegate callbacks. Reconcile with the style
        // mask once if AppKit never sends a completion notification.
        let timer = unsafe {
            NSTimer::timerWithTimeInterval_repeats_block(3.0, false, &block)
        };
        if let Some(previous) =
            self.fullscreen_transition.replace(Some(timer.clone()))
        {
            previous.invalidate();
        }
        self.restore_native_layout();
        unsafe {
            NSRunLoop::mainRunLoop()
                .addTimer_forMode(&timer, NSRunLoopCommonModes);
        }
    }

    fn end_fullscreen_transition(self: &Rc<Self>) {
        if let Some(timer) = self.fullscreen_transition.take() {
            timer.invalidate();
        }
        self.schedule_reposition();
    }

    fn uses_custom_layout(&self) -> bool {
        !self.closed.get()
            && self.fullscreen_transition.borrow().is_none()
            && !self
                .window
                .styleMask()
                .contains(NSWindowStyleMask::FullScreen)
    }

    fn schedule_reposition(self: &Rc<Self>) {
        assert_main_thread();
        if !self.uses_custom_layout()
            || self.repositioning.get()
            || self.scheduled.replace(true)
        {
            return;
        }

        let key = self.key;
        let block = RcBlock::new(move || {
            with_controller(key, |controller| {
                controller.scheduled.set(false);
                controller.reposition();
            });
        });
        unsafe {
            let modes = NSArray::from_slice(&[NSRunLoopCommonModes]);
            NSRunLoop::mainRunLoop().performInModes_block(&modes, &block);
        }
    }

    fn reposition(self: &Rc<Self>) {
        assert_main_thread();
        if !self.uses_custom_layout() || self.repositioning.replace(true) {
            return;
        }

        if let Some(anchor) = self.anchor.get() {
            if self.window.isVisible() {
                self.reposition_to(anchor);
            }
        } else {
            self.restore_native_layout();
        }
        self.repositioning.set(false);
    }

    fn reposition_to(self: &Rc<Self>, anchor: DomAnchorRect) {
        // AppKit can rebuild the title bar when a window is shown or restored.
        if self.current_buttons().is_none() {
            return;
        }
        let webview = self.webview.borrow();
        let anchor_in_webview =
            dom_rect_in_view(anchor, webview.bounds(), webview.isFlipped());
        let anchor_in_window =
            webview.convertRect_toView(anchor_in_webview, None);
        let mut adjustments = self.adjustments.borrow_mut();
        self.expand_titlebar_container(anchor_in_window, &mut adjustments);
        // Resizing the container can move the buttons through autoresizing.
        let Some(buttons) = self.current_buttons() else {
            return;
        };
        self.refresh_button_observers(&buttons);

        let group_min_y = buttons
            .iter()
            .map(|button| button.frame_in_window.origin.y)
            .fold(f64::INFINITY, f64::min);
        let group_max_y = buttons
            .iter()
            .map(|button| {
                button.frame_in_window.origin.y
                    + button.frame_in_window.size.height
            })
            .fold(f64::NEG_INFINITY, f64::max);
        let translation = anchor_in_window.origin.y
            + anchor_in_window.size.height / 2.0
            - (group_min_y + group_max_y) / 2.0;
        let previous = std::mem::take(&mut adjustments.buttons);
        for snapshot in buttons {
            let view = snapshot.button.into_super().into_super();
            let original = previous
                .iter()
                .find(|adjustment| std::ptr::eq(&*adjustment.view, &*view))
                .map_or_else(
                    || view.frame(),
                    |adjustment| {
                        adjustment.original_frame(&view, &snapshot.superview)
                    },
                );
            let mut target = view.frame();
            if translation.abs() >= 0.01 {
                let mut target_in_window = snapshot.frame_in_window;
                target_in_window.origin.y += translation;
                target.origin.y = snapshot
                    .superview
                    .convertRect_fromView(target_in_window, None)
                    .origin
                    .y;
            }
            adjustments.buttons.extend(FrameAdjustment::apply(
                view,
                snapshot.superview,
                original,
                target,
            ));
        }
    }

    fn expand_titlebar_container(
        &self,
        anchor_in_window: NSRect,
        adjustments: &mut TitlebarAdjustments,
    ) {
        let Some(close_button) = self
            .window
            .standardWindowButton(NSWindowButton::CloseButton)
        else {
            return;
        };
        // Keep the native titlebar's hit-test area around the moved buttons.
        let Some((container, superview)) = (unsafe {
            close_button.superview().and_then(|titlebar| {
                let container = titlebar.superview()?;
                let superview = container.superview()?;
                Some((container, superview))
            })
        }) else {
            return;
        };
        let original = adjustments.container.as_ref().map_or_else(
            || container.frame(),
            |adjustment| adjustment.original_frame(&container, &superview),
        );
        let frame_in_window = superview.convertRect_toView(original, None);
        let expanded_frame =
            expanded_titlebar_frame(frame_in_window, anchor_in_window);
        let target = superview.convertRect_fromView(expanded_frame, None);
        if target.origin.y != container.frame().origin.y
            || target.size.height != container.frame().size.height
        {
            // Buttons were adjusted relative to the expanded container. Restore
            // them before resetting its size so AppKit can autoresize them.
            adjustments.restore_buttons(&self.window);
        }
        adjustments.container =
            FrameAdjustment::apply(container, superview, original, target);
    }

    fn current_buttons(&self) -> Option<Vec<ButtonSnapshot>> {
        let buttons = [
            self.window
                .standardWindowButton(NSWindowButton::CloseButton)?,
            self.window
                .standardWindowButton(NSWindowButton::MiniaturizeButton)?,
            self.window
                .standardWindowButton(NSWindowButton::ZoomButton)?,
        ];

        buttons
            .into_iter()
            .map(|button| {
                if button.isHiddenOrHasHiddenAncestor()
                    || !button.window().is_some_and(|window| {
                        std::ptr::eq(&*window, &*self.window)
                    })
                {
                    return None;
                }
                let superview = unsafe { button.superview() }?;
                let frame_in_window =
                    superview.convertRect_toView(button.frame(), None);
                Some(ButtonSnapshot {
                    button,
                    superview,
                    frame_in_window,
                })
            })
            .collect()
    }

    fn refresh_button_observers(self: &Rc<Self>, buttons: &[ButtonSnapshot]) {
        let current_ids: Vec<_> = buttons
            .iter()
            .map(|snapshot| Retained::as_ptr(&snapshot.button) as usize)
            .collect();
        let observed_ids: Vec<_> = self
            .button_observers
            .borrow()
            .iter()
            .map(|observed| Retained::as_ptr(&observed.button) as usize)
            .collect();
        if current_ids == observed_ids {
            return;
        }

        self.remove_button_observers();
        let center = NSNotificationCenter::defaultCenter();
        let queue = NSOperationQueue::mainQueue();
        let mut observers = self.button_observers.borrow_mut();
        for snapshot in buttons {
            let previously_posted_frame_changes =
                snapshot.button.postsFrameChangedNotifications();
            snapshot.button.setPostsFrameChangedNotifications(true);
            let key = self.key;
            let block =
                RcBlock::new(move |_notification: NonNull<NSNotification>| {
                    with_controller(key, |controller| {
                        if !controller.repositioning.get() {
                            controller.schedule_reposition();
                        }
                    });
                });
            let token = unsafe {
                center.addObserverForName_object_queue_usingBlock(
                    Some(NSViewFrameDidChangeNotification),
                    Some(&snapshot.button),
                    Some(&queue),
                    &block,
                )
            };
            observers.push(ObservedButton {
                button: snapshot.button.clone(),
                previously_posted_frame_changes,
                token,
            });
        }
    }

    fn remove_button_observers(&self) {
        let center = NSNotificationCenter::defaultCenter();
        for observed in self.button_observers.borrow_mut().drain(..) {
            let token: &AnyObject =
                AsRef::<AnyObject>::as_ref(&*observed.token);
            unsafe {
                center.removeObserver(token);
            }
            observed.button.setPostsFrameChangedNotifications(
                observed.previously_posted_frame_changes,
            );
        }
    }

    fn restore_native_layout(&self) {
        self.remove_button_observers();
        let mut adjustments = self.adjustments.take();
        adjustments.restore_buttons(&self.window);
        if let Some(container) = adjustments.container {
            container.restore(&self.window);
        }
    }

    fn cleanup(&self) {
        assert_main_thread();
        if self.closed.replace(true) {
            return;
        }
        if let Some(timer) = self.fullscreen_transition.take() {
            timer.invalidate();
        }
        self.restore_native_layout();
        let center = NSNotificationCenter::defaultCenter();
        for token in self.window_observers.borrow_mut().drain(..) {
            let token: &AnyObject = AsRef::<AnyObject>::as_ref(&*token);
            unsafe {
                center.removeObserver(token);
            }
        }
    }
}

fn with_controller(
    key: usize,
    callback: impl FnOnce(&Rc<TrafficLightController>),
) {
    let controller =
        CONTROLLERS.with(|controllers| controllers.borrow().get(&key).cloned());
    if let Some(controller) = controller {
        callback(&controller);
    }
}

fn restore_owned_vertical_frame(
    current: NSRect,
    before: NSRect,
    applied: NSRect,
    parent_height_change: f64,
) -> NSRect {
    // A top-anchored AppKit view can move with the enclosing window during
    // resize. Preserve that movement and any width changes during restoration.
    let movement = current.origin.y - applied.origin.y;
    let mut restored = current;
    if (movement == 0.0 || movement == parent_height_change)
        && current.size.height == applied.size.height
    {
        restored.origin.y = before.origin.y + movement;
        restored.size.height = before.size.height;
    }
    restored
}

fn dom_rect_in_view(
    anchor: DomAnchorRect,
    bounds: NSRect,
    flipped: bool,
) -> NSRect {
    let scale_x = bounds.size.width / anchor.viewport_width;
    let scale_y = bounds.size.height / anchor.viewport_height;
    let origin_x = bounds.origin.x + anchor.x * scale_x;
    let origin_y = if flipped {
        bounds.origin.y + anchor.y * scale_y
    } else {
        bounds.origin.y + bounds.size.height
            - (anchor.y + anchor.height) * scale_y
    };
    NSRect::new(
        NSPoint::new(origin_x, origin_y),
        NSSize::new(anchor.width * scale_x, anchor.height * scale_y),
    )
}

fn expanded_titlebar_frame(frame: NSRect, anchor: NSRect) -> NSRect {
    let min_y = frame.origin.y.min(anchor.origin.y);
    let max_y = (frame.origin.y + frame.size.height)
        .max(anchor.origin.y + anchor.size.height);
    NSRect::new(
        NSPoint::new(frame.origin.x, min_y),
        NSSize::new(frame.size.width, max_y - min_y),
    )
}

fn assert_main_thread() {
    assert!(
        MainThreadMarker::new().is_some(),
        "traffic-light AppKit access must run on the main thread"
    );
}

unsafe fn upsert_controller(
    window_ptr: *mut std::ffi::c_void,
    webview_ptr: *mut std::ffi::c_void,
) -> Result<Rc<TrafficLightController>, String> {
    assert_main_thread();
    let key = window_ptr as usize;
    let window = unsafe { Retained::retain(window_ptr.cast::<NSWindow>()) }
        .ok_or_else(|| "NSWindow was released".to_string())?;
    let webview = unsafe { Retained::retain(webview_ptr.cast::<NSView>()) }
        .ok_or_else(|| "WKWebView was released".to_string())?;

    Ok(CONTROLLERS.with(|controllers| {
        let mut controllers = controllers.borrow_mut();
        if let Some(controller) = controllers.get(&key) {
            controller.webview.replace(webview);
            return controller.clone();
        }
        let controller = TrafficLightController::new(key, window, webview);
        controllers.insert(key, controller.clone());
        controller
    }))
}

pub fn install(window: &WebviewWindow) -> tauri::Result<()> {
    window.with_webview(|platform_webview| {
        if let Err(error) = unsafe {
            upsert_controller(
                platform_webview.ns_window(),
                platform_webview.inner(),
            )
        } {
            tracing::warn!(
                "Failed to install native traffic-light positioning: {error}"
            );
        }
    })
}

#[tracing::instrument(skip_all, level = "info")]
#[tauri::command]
pub async fn update_traffic_lights_anchor(
    window: WebviewWindow,
    anchor: Option<DomAnchorRect>,
) -> Result<(), String> {
    if anchor.is_some_and(|anchor| !anchor.is_valid()) {
        return Err("invalid titlebar anchor geometry".to_string());
    }

    let (result_tx, result_rx) = tokio::sync::oneshot::channel();
    window
        .with_webview(move |platform_webview| {
            let result = unsafe {
                upsert_controller(
                    platform_webview.ns_window(),
                    platform_webview.inner(),
                )
            }
            .map(|controller| {
                controller.anchor.set(anchor);
                controller.schedule_reposition();
            });
            let _ = result_tx.send(result);
        })
        .map_err(|error| error.to_string())?;

    result_rx.await.map_err(|error| error.to_string())?
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn expands_native_titlebar_to_contain_the_dom_titlebar() {
        let frame =
            NSRect::new(NSPoint::new(0.0, 772.0), NSSize::new(1280.0, 28.0));
        let anchor =
            NSRect::new(NSPoint::new(0.0, 752.0), NSSize::new(1280.0, 48.0));

        assert_eq!(expanded_titlebar_frame(frame, anchor), anchor);
        assert_eq!(expanded_titlebar_frame(anchor, frame), anchor);
        assert_eq!(expanded_titlebar_frame(anchor, anchor), anchor);
    }

    #[test]
    fn restores_only_our_vertical_adjustment_and_preserves_a_native_resize() {
        let before =
            NSRect::new(NSPoint::new(0.0, 772.0), NSSize::new(1280.0, 28.0));
        let applied =
            NSRect::new(NSPoint::new(0.0, 752.0), NSSize::new(1280.0, 48.0));
        let resized =
            NSRect::new(NSPoint::new(5.0, 852.0), NSSize::new(1440.0, 48.0));
        let expected =
            NSRect::new(NSPoint::new(5.0, 872.0), NSSize::new(1440.0, 28.0));

        assert_eq!(
            restore_owned_vertical_frame(applied, before, applied, 0.0),
            before
        );
        assert_eq!(
            restore_owned_vertical_frame(resized, before, applied, 100.0),
            expected
        );

        let appkit =
            NSRect::new(NSPoint::new(0.0, 900.0), NSSize::new(1440.0, 34.0));
        assert_eq!(
            restore_owned_vertical_frame(appkit, before, applied, 100.0),
            appkit
        );
        assert_eq!(
            restore_owned_vertical_frame(resized, before, applied, 50.0),
            resized
        );
    }

    #[test]
    fn converts_dom_rect_for_unflipped_appkit_view() {
        let rect = dom_rect_in_view(
            DomAnchorRect {
                x: 20.0,
                y: 10.0,
                width: 100.0,
                height: 40.0,
                viewport_width: 400.0,
                viewport_height: 300.0,
            },
            NSRect::new(NSPoint::new(5.0, 7.0), NSSize::new(800.0, 600.0)),
            false,
        );

        assert_eq!(rect.origin, NSPoint::new(45.0, 507.0));
        assert_eq!(rect.size, NSSize::new(200.0, 80.0));
    }

    #[test]
    fn converts_dom_rect_for_flipped_appkit_view() {
        let rect = dom_rect_in_view(
            DomAnchorRect {
                x: 20.0,
                y: 10.0,
                width: 100.0,
                height: 40.0,
                viewport_width: 400.0,
                viewport_height: 300.0,
            },
            NSRect::new(NSPoint::new(5.0, 7.0), NSSize::new(800.0, 600.0)),
            true,
        );

        assert_eq!(rect.origin, NSPoint::new(45.0, 27.0));
        assert_eq!(rect.size, NSSize::new(200.0, 80.0));
    }
}
