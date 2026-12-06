// Copyright (c) 2026 Johan Mattsson
// License: MIT

#![doc = include_str!("../README.md")]

use gloo_console::log;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::{
    HtmlDocument, HtmlElement, HtmlInputElement, HtmlSelectElement, HtmlTextAreaElement, NodeList,
};

/// The result type used by this library.
pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    NotFound(String),
    BrowserError(String),
    Attribute(String),
    Other(String),
}

impl Error {
    pub fn new(message: impl Into<String>) -> Self {
        Self::Other(message.into())
    }
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NotFound(message)
            | Self::Attribute(message)
            | Self::BrowserError(message)
            | Self::Other(message) => {
                write!(f, "{}", message)
            }
        }
    }
}

impl std::error::Error for Error {}

fn browser_error_message(value: JsValue) -> String {
    value.as_string().unwrap_or_else(|| format!("{value:?}"))
}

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
/// be callable from JS. The JavaScript function in this example has the name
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

/// Gets an attribute from the first element matching `selector`.
/// Returns `Ok(None)` if no matching element or attribute exists.
pub fn get_attribute(selector: &str, attribute_name: &str) -> Option<String> {
    let Some(element) = get_element(selector) else {
        return None;
    };

    element.get_attribute(attribute_name)
}

/// Queries the document for the first element matching the given selector.
/// Returns `None` if no element is found. Invalid selectors return an error.
pub fn get_element(selector: &str) -> Option<HtmlElement> {
    let document = get_document();

    if document.is_err() {
        return None;
    }

    let document = document.unwrap();
    let elements = document.query_selector_all(selector);

    if elements.is_err() {
        return None;
    }

    let elements = elements.unwrap();

    let Some(node) = elements.item(0) else {
        return None;
    };

    let element = node.dyn_into::<HtmlElement>();

    if element.is_err() {
        return None;
    }

    let element = element.unwrap();
    Some(element)
}

/// Returns all HTML elements matching `selector`.
pub fn get_elements(selector: &str) -> Vec<HtmlElement> {
    let document = get_document();

    if document.is_err() {
        return Vec::new();
    }

    let document = document.unwrap();
    let elements = document.query_selector_all(selector);

    if elements.is_err() {
        return Vec::new();
    }

    let elements = elements.unwrap();
    let element_list = node_list_to_vec(elements, selector);

    if element_list.is_err() {
        return Vec::new();
    }

    element_list.unwrap()
}

/// Sets the inner HTML of every element matching `selector`.
pub fn inner_html(selector: &str, html: &str) -> Result<()> {
    let elements = query_elements(selector);

    if elements.len() == 0 {
        return Err(Error::NotFound("No elements found".into()));
    }

    for element in elements {
        element.set_inner_html(html);
    }

    Ok(())
}

/// Sets the inner text of elements matching `selector`.
pub fn inner_text(selector: &str, text: &str) -> Result<()> {
    let elements = query_elements(selector);

    if elements.is_empty() {
        return Err(Error::new("No elements found"));
    }

    for element in elements {
        element.set_text_content(Some(text));
    }

    Ok(())
}

/// Gets the value from an `<input>`, `<textarea>`, or `<select>` matching
/// `selector`.
///
/// Returns `None` if no matching element exists.
pub fn get_value(selector: &str) -> Option<String> {
    let Some(element) = get_element(selector) else {
        return None;
    };

    if let Some(input) = element.dyn_ref::<HtmlInputElement>() {
        return Some(input.value());
    }

    if let Some(textarea) = element.dyn_ref::<HtmlTextAreaElement>() {
        return Some(textarea.value());
    }

    if let Some(select) = element.dyn_ref::<HtmlSelectElement>() {
        return Some(select.value());
    }

    None
}

/// Gets an input value, returning an empty string if no value is available.
pub fn try_get_value(selector: &str) -> String {
    let value = get_value(selector);
    value.unwrap_or_default()
}

/// Sets the inner HTML of matching elements
pub fn try_inner_html(selector: &str, html: &str) {
    let _ = inner_html(selector, html);
}

/// Sets the inner text of matching elements
pub fn try_inner_text(selector: &str, text: &str) {
    let _ = inner_text(selector, text);
}

fn get_document() -> Result<web_sys::Document> {
    let window = web_sys::window().ok_or(Error::BrowserError("No window.".into()))?;
    window
        .document()
        .ok_or(Error::BrowserError("Document not found.".into()))
}

fn query_elements(selector: &str) -> Vec<HtmlElement> {
    let doc = get_document();

    if doc.is_err() {
        return Vec::new();
    }

    let doc = doc.unwrap();
    let elements = doc.query_selector_all(selector);

    if elements.is_err() {
        return Vec::new();
    }

    let elements = elements.unwrap();
    let elements = node_list_to_vec(elements, selector);

    if elements.is_err() {
        return Vec::new();
    }

    elements.unwrap()
}

fn node_list_to_vec(list: NodeList, selector: &str) -> Result<Vec<HtmlElement>> {
    (0..list.length())
        .filter_map(|index| list.item(index))
        .map(|node| {
            node.dyn_into::<HtmlElement>()
                .map_err(|_| Error::NotFound(selector.to_string()))
        })
        .collect()
}

/// Gets a value from a cookie.
///
/// Returns `None` if the cookie does not exist.
pub fn get_cookie_value(name: &str) -> Option<String> {
    let document = get_document();

    if document.is_err() {
        return None;
    }

    let document = document.unwrap();
    let html_document = document.dyn_into::<HtmlDocument>();

    if html_document.is_err() {
        return None;
    }

    let html_document = html_document.unwrap();
    let cookies = html_document.cookie();

    if cookies.is_err() {
        return None;
    }

    let cookies = cookies.unwrap();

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

/// Sets a cookie that expires in ten years.
pub fn set_cookie_value(name: &str, value: &str) -> Result<()> {
    const MAX_AGE: u64 = 60 * 60 * 24 * 365 * 10;

    let document = get_document()?;
    let html_document = document
        .dyn_into::<HtmlDocument>()
        .map_err(|_| Error::BrowserError("Document does not support cookies".to_string()))?;

    let cookie = format!("{name}={value}; path=/; Max-Age={MAX_AGE}");
    html_document
        .set_cookie(&cookie)
        .map_err(|error| Error::BrowserError(browser_error_message(error)))
}

/// Sets a session cookie that expires when the browser session ends.
pub fn set_session_cookie_value(name: &str, value: &str) -> Result<()> {
    let document = get_document()?;
    let html_document = document
        .dyn_into::<HtmlDocument>()
        .map_err(|_| Error::BrowserError("Document does not support cookies".to_string()))?;

    let cookie = format!("{name}={value}; path=/");
    html_document
        .set_cookie(&cookie)
        .map_err(|error| Error::BrowserError(browser_error_message(error)))
}

/// A callback registered with `#[callback(someFoo)]` can be retrieved via
/// `get_callback("someFoo")`. This is useful for assigning the callback to
/// HTML elements without generating an HTML string.
///
/// Example:
///
/// ```rust,ignore
/// use web_sys::HtmlImageElement;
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
///     img.set_src("image.png");
/// }
/// ```
pub fn get_callback(name: &str) -> Option<js_sys::Function> {
    let window = web_sys::window()?;
    let value = js_sys::Reflect::get(&window, &JsValue::from_str(name)).ok()?;
    value.dyn_into::<js_sys::Function>().ok()
}

/// Handle for the state and DOM element of a generated web component.
pub trait ComponentHandle {
    /// The Rust component struct stored for each instance.
    type State;

    /// Validates and sets an observed attribute on the DOM element.
    fn set_attribute<T>(&self, name: &str, value: T) -> Result<()>
    where
        T: ToString;

    /// Validates and sets an observed attribute from a string value.
    fn set_attribute_string(&self, name: &str, value: &str) -> Result<()>;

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

    /// Returns content of the component's HTML element.
    /// Returns `Ok(None)` if the element is no longer in the document.
    fn get_content(&self) -> Option<String> {
        let id = self.get_id();

        let Some(tag) = get_element_by_id(&id) else {
            return None;
        };

        Some(tag.inner_html())
    }

    /// Returns content of the component's HTML element, or an empty string
    /// if the element is missing or an error occurs.
    /// This convenience method intentionally ignores errors.
    fn try_get_content(&self) -> String {
        let content = self.get_content();

        if content.is_none() {
            return String::new();
        }

        content.unwrap_or_default()
    }
}

/// Lifecycle hooks for a custom HTML element (web component) created with `#[component]`.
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

/// Gets an HTML element by its DOM ID.
/// Returns None if no element with that ID exists.
pub fn get_element_by_id(id: &str) -> Option<HtmlElement> {
    let document = get_document();

    if document.is_err() {
        return None;
    }

    let document = document.unwrap();

    let Some(element) = document.get_element_by_id(id) else {
        return None;
    };

    let element = element.dyn_into::<HtmlElement>();

    if element.is_err() {
        return None;
    }

    Some(element.unwrap())
}

/// Removes a CSS class from an HTML element.
pub fn remove_css_class(element: &HtmlElement, css_class: &str) -> Result<()> {
    use js_sys::Array;

    let tokens = Array::new();
    tokens.push(&JsValue::from_str(css_class));
    element
        .class_list()
        .remove(&tokens)
        .map_err(|error| Error::BrowserError(browser_error_message(error)))
}

/// Adds a CSS class to an HTML element.
pub fn add_css_class(element: &HtmlElement, css_class: &str) -> Result<()> {
    use js_sys::Array;

    let tokens = Array::new();
    tokens.push(&JsValue::from_str(css_class));
    element
        .class_list()
        .add(&tokens)
        .map_err(|error| Error::BrowserError(browser_error_message(error)))
}

/// Find the component struct from a child tag.
///
/// For example you can get the SomeThingComponent in the onclick handler like this:
///
/// ```html
/// <some-thing>
///     <div>Message: <span class="message"></span></div>
///     <button type="button" onclick="updateComponent(this)">Update Message</button>
/// <some-thing>
/// ```
///
/// ```rust
/// #[callback("updateComponent")]
/// fn update_component(element: HtmlElement) {
///     let component = get_parent_component::<SomeThingComponent>(&element);
/// }
/// ```
pub fn get_parent_component<T>(element: &HtmlElement) -> Option<T>
where
    T: ComponentTag,
{
    let tag = T::get_tag_name();
    let component_element = element.closest(tag);

    if component_element.is_err() {
        return None;
    }

    let component_element = component_element.unwrap();

    if component_element.is_none() {
        return None;
    }

    let component_element = component_element.unwrap();
    let component_element = component_element.dyn_into::<HtmlElement>();
    let component_element = component_element.unwrap();
    let id = component_element.id();

    if id.is_empty() {
        return None;
    }

    let compoent = T::get_component(id.as_str());
    compoent
}

/// These methods are provided by the macro when you annotate the struct.
/// ```
/// #[component("some-thing")]
/// struct SomeThing {
/// }
/// ```
///
/// The trait SomeThingComponent is generated by the component macro. Use it
/// like this:
/// ```
/// impl SomeThingComponent {
///     fn say_hello(&self) -> Result<(), ()> {
///         let _ = self.child_text(".message", "Hello World");
///     }
/// }
/// ```
pub trait ComponentTag {
    /// Get the web compoent from its id tag.
    fn get_component(id: &str) -> Option<Self>
    where
        Self: Sized;

    /// Get the name of the tag for this coponent. For example, some-data till
    /// be returned if the component tag is `<some-data></some-date>`
    fn get_tag_name() -> &'static str;
    fn get_id(&self) -> String;

    /// Set text for child nodes of the component.
    /// For example:
    /// ```
    /// <some-form>
    ///     <h1>Heading</h1>
    ///     <p class="content"></p>
    /// </some-form>
    ///
    /// The content p can be updated like this:
    /// `component.child_text("content", "Info ..");`
    /// ```
    fn child_text(&self, selector: &str, text: &str) -> Result<()> {
        let id = self.get_id();
        let component_selector = format!("#{id} {selector}");
        inner_text(component_selector.as_str(), text)
    }

    /// Set html for child nodes of the component.
    /// For example:
    /// ```
    /// <some-form>
    ///     <h1>Heading</h1>
    ///     <p class="content"></p>
    /// </some-form>
    ///
    /// The content p can be updated like this:
    /// `component.child_text("content", "<b>Info ..</b>");`
    /// ```
    fn child_html(&self, selector: &str, html_content: &str) -> Result<()> {
        let id = self.get_id();
        let component_selector = format!("#{id} {selector}");
        inner_html(component_selector.as_str(), html_content)
    }

    /// Get html tags inside the component.
    /// For example:
    /// ```
    /// <some-form>
    ///     <p class="content"></p>
    /// </some-form>/
    ///
    /// The p tag can be obtanied like this: `component.get_children("content");`
    fn get_children(&self, selector: &str) -> Vec<HtmlElement> {
        let id = self.get_id();
        let component_selector = format!("#{id} {selector}");
        get_elements(component_selector.as_str())
    }
}
