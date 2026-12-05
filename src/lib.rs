// Copyright (c) 2026 Johan Mattsson
// License: MIT

#![doc = include_str!("../README.md")]

use gloo_console::{error, log};
use wasm_bindgen::JsCast;
use web_sys::{
    Element, HtmlDocument, HtmlElement, HtmlInputElement, HtmlSelectElement, HtmlTextAreaElement,
    NodeList,
};

pub type SharedComponent<T> = std::rc::Rc<std::cell::RefCell<T>>;

pub mod prelude;

pub use serde;
pub use serde_json;

pub struct InitFn(pub fn());
inventory::collect!(InitFn);

pub struct InitComponentFn(pub fn());
inventory::collect!(InitComponentFn);

pub struct UpdateComponentFn {
    pub component: &'static str,
    pub dispatch: fn(&str),
}
inventory::collect!(UpdateComponentFn);

/// Global counter shared by all components created by the #[component] macro.
/// The proc-macro-generated code will increment this to obtain a unique wasm id.
pub static NEXT_COMPONENT_COUNTER: std::sync::atomic::AtomicU32 =
    std::sync::atomic::AtomicU32::new(1);

#[derive(Debug, Clone, Copy)]
pub struct Error;

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "kaja_web::Error")
    }
}

impl std::error::Error for Error {}

pub struct CallbackRegistration {
    pub register: fn(),
}

inventory::collect!(CallbackRegistration);

/// Register callbacks that can be used in JS to run Rust functions in the WASM
/// module. This needs to run when the WASM bundle is loaded.
///
/// ```rust,ignore
/// #[wasm_bindgen(start)]
/// pub fn init() {
///     init_callbacks();
/// }
/// ```
///
/// The Rust functions are marked with the `#[callback]` attribute in order to
/// be callable from JS. The JS function in this example has the name
/// `testCallback`. Note that camel case is used in JS and regular snake case
/// is used in Rust for the same function.
///
/// ```rust,ignore
/// #[callback(testCallback)]
/// pub fn test_callback() {
/// }
/// ```
///
/// ```rust,ignore
/// let html = html!{{
///     <button onclick="testCallback()">Test</button>
/// }};
/// ```
pub fn init_callbacks() {
    for init in inventory::iter::<InitFn> {
        (init.0)();
    }

    for init in inventory::iter::<InitComponentFn> {
        (init.0)();
    }
}

/// Get tag attribure from the selector. For example: `get_attribut("#someId", "test")`
/// returns the test attribute from the element with id `someId`.
pub fn get_attribute(selector: &str, attribut_name: &str) -> Option<String> {
    let component = get_element(selector)?;
    let attribute = component.get_attribute(attribut_name)?;
    Some(attribute)
}

/// Queries the document for a single element matching the given selector.
/// Returns `None` if no element is found. Returns first matching element if multiple are found.
pub fn get_element(selector: &str) -> Option<HtmlElement> {
    let window = web_sys::window().ok_or(Error).ok()?;
    let document = window.document().ok_or(Error).ok()?;
    let elements = document
        .query_selector_all(selector)
        .map_err(|_| Error)
        .ok()?;

    if elements.length() == 0 {
        return None;
    }

    if elements.length() > 1 {
        let msg = format!(
            "Expecting a single element, found {} instead, for {}",
            elements.length(),
            selector
        );

        error!(msg);
    }

    if let Some(node) = elements.item(0) {
        if let Ok(element) = node.dyn_into::<HtmlElement>() {
            return Some(element);
        }
    }

    None
}

/// Returns all elements matching the given selector.
/// For example: `get_elements(".test")` would return all elements with the class `test`.
pub fn get_elements(selector: &str) -> Vec<HtmlElement> {
    let window = web_sys::window();

    if window.is_none() {
        return Vec::new();
    }

    let document = window.unwrap().document();

    if document.is_none() {
        return Vec::new();
    }

    let elements = document.unwrap().query_selector_all(selector);

    if elements.is_err() {
        let msg = format!("Failed to query selector all: {:?}", selector);
        error!(msg);
        return Vec::new();
    }

    return node_list_to_vec(elements.unwrap());
}

/// Sets the inner HTML of the elements matching the given selector.
/// Returns an error if no element is found.
pub fn inner_html(selector: &str, html: &str) -> std::result::Result<(), Error> {
    let window = web_sys::window().ok_or(Error)?;
    let document = window.document().ok_or(Error)?;

    let elements = document.query_selector_all(selector).map_err(|_| Error)?;

    if elements.length() == 0 {
        return Err(Error);
    }

    for i in 0..elements.length() {
        if let Some(node) = elements.item(i) {
            if let Ok(element) = node.dyn_into::<Element>() {
                element.set_inner_html(html);
            }
        }
    }

    Ok(())
}

/// Sets the inner text of the elements matching the given selector.
/// Returns an error if no element are found.
pub fn inner_text(selector: &str, text: &str) -> std::result::Result<(), Error> {
    let window = web_sys::window().ok_or(Error)?;
    let document = window.document().ok_or(Error)?;

    let elements = document.query_selector_all(selector).map_err(|_| Error)?;

    if elements.length() == 0 {
        return Err(Error);
    }

    for i in 0..elements.length() {
        if let Some(node) = elements.item(i) {
            if let Ok(element) = node.dyn_into::<Element>() {
                element.set_text_content(Some(text));
            }
        }
    }

    Ok(())
}

/// Gets the value from an `<input>`, `<textarea>`, or `<select>` matching `selector`.
/// ```html
/// <input type="text" id="test" value="test value" />
/// ```
pub fn get_value(selector: &str) -> Option<String> {
    let element = get_element(selector)?;

    if let Some(input) = element.dyn_ref::<HtmlInputElement>() {
        return Some(input.value());
    }

    if let Some(textarea) = element.dyn_ref::<HtmlTextAreaElement>() {
        return Some(textarea.value());
    }

    let element: HtmlSelectElement = element.dyn_into().ok()?;
    Some(element.value())
}

/// Get value from input tag, or return an empty string if no value is found.
pub fn try_get_value(selector: &str) -> String {
    let value = get_value(selector);
    return value.unwrap_or_default();
}

/// Sets the inner HTML of elements matching the given selector, if at least one exists.
pub fn try_inner_html(selector: &str, html: &str) {
    let _ = inner_html(selector, html);
}

/// Sets the inner text of elements matching the given selector, if at least one exists.
pub fn try_inner_text(selector: &str, text: &str) {
    let _ = inner_text(selector, text);
}

fn node_list_to_vec(list: NodeList) -> Vec<HtmlElement> {
    (0..list.length())
        .filter_map(|i| list.item(i))
        .filter_map(|node| node.dyn_into::<HtmlElement>().ok())
        .collect()
}

/// Get a value set in any cookie.
pub fn get_cookie_value(name: &str) -> Option<String> {
    let window = web_sys::window().ok_or(Error).ok()?;
    let document = window.document().ok_or(Error).ok()?;

    let cookies = if let Ok(html_doc) = document.dyn_into::<HtmlDocument>() {
        html_doc.cookie().unwrap_or_default()
    } else {
        String::new()
    };

    for cookie in cookies.split(';') {
        let cookie = cookie.trim();
        if let Some((key, value)) = cookie.split_once('=') {
            if key == name {
                return Some(value.to_string());
            }
        }
    }

    None
}

/// Set a cookie value.
pub fn set_cookie_value(name: &str, value: &str) -> std::result::Result<(), Error> {
    let window = web_sys::window().ok_or(Error)?;
    let document = window.document().ok_or(Error)?;
    const MAX_AGE: u64 = 60 * 60 * 24 * 365 * 10; // in seconds

    if let Ok(html_doc) = document.dyn_into::<HtmlDocument>() {
        let cookie = format!("{}={}; path=/; Max-Age={}", name, value, MAX_AGE);
        html_doc.set_cookie(&cookie).map_err(|_| Error)?;
        return Ok(());
    }

    Err(Error)
}

/// Set a session cookie, it will be deleted when the browser is closed.
pub fn set_session_cookie_value(name: &str, value: &str) -> std::result::Result<(), Error> {
    let window = web_sys::window().ok_or(Error)?;
    let document = window.document().ok_or(Error)?;

    if let Ok(html_doc) = document.dyn_into::<HtmlDocument>() {
        let cookie = format!("{}={}; path=/", name, value);
        html_doc.set_cookie(&cookie).map_err(|_| Error)?;
        return Ok(());
    }

    Err(Error)
}

/// A callback registerd with `#[callback(someFoo)]` can be retrieved via
/// `get_callback("someFoo")`. This is usefull for assigning the callback
/// to HTML elements without generating an HTML string.
///
/// Example:
/// ```rust,ignore
/// use web_sys::HtmlImageElement;
/// use gloo_console::log;
///
/// #[callback(imageLoaded)]
/// pub fn image_loaded_callback(event: web_sys::Event) {
///     log!("Image loaded. Processing it ...");
/// }
///
/// fn create_image() {
///     let window = web_sys::window().unwrap();
///     let document = window.document().unwrap();
///
///     let img = document
///         .create_element("img")
///         .unwrap()
///         .dyn_into::<HtmlImageElement>()
///         .unwrap();
///
///     let onload_callback = get_callback("imageLoaded");
///     img.set_onload(onload_callback.as_ref());
///
///     img.set_src(&blob_url);
/// }
/// ```
pub fn get_callback(name: &str) -> Option<js_sys::Function> {
    let window = web_sys::window()?;

    if let Ok(val) = js_sys::Reflect::get(&window, &wasm_bindgen::JsValue::from_str(name)) {
        if let Ok(func) = val.dyn_into::<js_sys::Function>() {
            return Some(func);
        } else {
            log!(
                "Not a callback function: ",
                name,
                "Did you run init_callbacks()?"
            );
        }
    }
    None
}

/// Handle for the state and DOM element of a generated web component.
///
/// ```rust,ignore
/// let value: Option<bool> = component.get_attribute("enabled");
/// component.set_attribute("enabled", true)?;
/// component.with(|state| log!("State:", state));
/// # Ok::<(), kaja_web::Error>(())
/// ```
pub trait ComponentHandle {
    /// The Rust component struct stored for each instance.
    type State;

    /// Validates and sets an observed attribute on the DOM element.
    fn set_attribute<T>(&self, name: &str, value: T) -> std::result::Result<(), Error>
    where
        T: ToString;

    /// Validates and sets an observed attribute from a string value.
    fn set_attribute_string(&self, name: &str, value: &str) -> std::result::Result<(), Error>;

    /// Returns an attribute value as a string.
    fn get_attribute_string(&self, name: &str) -> Option<String>;

    /// Returns an attribute value parsed into the requested type.
    fn get_attribute<T>(&self, name: &str) -> Option<T>
    where
        T: serde::de::DeserializeOwned;

    /// Returns shared access to the component struct.
    fn get_attributes(&self) -> std::rc::Rc<std::cell::RefCell<Self::State>>;

    /// Borrows the component struct immutably.
    fn borrow(&self) -> std::cell::Ref<'_, Self::State>;

    /// Borrows the component struct mutably.
    fn borrow_mut(&self) -> std::cell::RefMut<'_, Self::State>;

    /// Applies a function to the component struct mutably.
    fn with_mut<F>(&self, f: F)
    where
        F: FnOnce(&mut Self::State);

    /// Applies a function to the component struct immutably.
    fn with<F>(&self, f: F)
    where
        F: FnOnce(&Self::State);

    /// Returns the DOM ID of the component instance.
    fn get_id(&self) -> String;

    /// Returns content of an HTML tag.
    fn get_content(&self) -> Option<String> {
        let id = self.get_id();
        let tag = get_element_by_id(&id)?;
        Some(tag.inner_html())
    }

    /// Returns content of an HTML tag or an empty String if no tag was found.
    fn try_get_content(&self) -> String {
        self.get_content().unwrap_or_default()
    }
}

/// Lifecycle hooks for a custom HTML element created with `#[component]`.
///
/// ```rust,ignore
/// impl Component for MainComponent {
///     fn connected(&self) {
///         log!("Connected:", self.get_id());
///     }
///
///     fn disconnected(&self) {
///         log!("Disconnected:", self.get_id());
///     }
///
///     fn attribute_changed(&self, name: &str, old: &str, new: &str) {
///         log!("Changed:", name, old, new);
///     }
/// }
/// ```
pub trait Component: Default + ComponentHandle {
    /// Called when the element is added to the document.
    fn connected(&self) {}

    /// Called when the element is removed from the document.
    fn disconnected(&self) {}

    /// Called when an observed component attribute changes.
    fn attribute_changed(&self, name: &str, _old_value: &str, _new_value: &str) {
        log!("Attribute changed but no update handler for ", name);
    }
}

/// Get HTML element by ID
pub fn get_element_by_id(id: &str) -> Option<HtmlElement> {
    let window = web_sys::window().ok_or(Error).ok()?;
    let document = window.document().ok_or(Error).ok()?;
    let element = document.get_element_by_id(id)?;
    let html_element = element.dyn_into::<HtmlElement>().ok()?;
    Some(html_element)
}

/// Drop CSS class from CSS class list
pub fn remove_css_class(element: &HtmlElement, css_class: &str) {
    use js_sys::Array;
    use wasm_bindgen::JsValue;

    let token = {
        let arr = Array::new();
        arr.push(&JsValue::from_str(css_class));
        arr
    };

    let _ = element.class_list().remove(&token);
}

/// Add CSS class to CSS class list
pub fn add_css_class(element: &HtmlElement, css_class: &str) {
    use js_sys::Array;
    use wasm_bindgen::JsValue;

    let token = {
        let arr = Array::new();
        arr.push(&JsValue::from_str(css_class));
        arr
    };

    let _ = element.class_list().add(&token);
}
