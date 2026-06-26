#![allow(non_snake_case)]

use dioxus::prelude::*;
use ggb_converter::{GgbMeta, ggb_to_json, json_to_ggb};
use wasm_bindgen::{JsCast, JsValue};

fn main() {
    dioxus::launch(App);
}

async fn read_file_bytes(file: &dioxus::html::FileData) -> Result<Vec<u8>, String> {
    use wasm_bindgen_futures::JsFuture;
    let web_file = file.inner().downcast_ref::<web_sys::File>().ok_or("not a web_sys::File")?;
    let buf = JsFuture::from(web_file.array_buffer()).await.map_err(|e| format!("{e:?}"))?;
    let array = js_sys::Uint8Array::new(&buf);
    Ok(array.to_vec())
}

#[component]
fn App() -> Element {
    let mut mode = use_signal(|| 0usize);
    let mut ggb_name = use_signal(String::new);
    let mut json_out = use_signal(String::new);
    let mut meta = use_signal(GgbMeta::default);
    let mut st_a = use_signal(String::new);
    let mut json_in = use_signal(String::new);
    let mut ggb_blob = use_signal(|| Option::<Vec<u8>>::None);
    let mut repairs = use_signal(Vec::<String>::new);
    let mut st_b = use_signal(String::new);
    let on_ggb_upload = move |evt: Event<FormData>| {
        spawn(async move {
            let files = evt.files();
            if let Some(file) = files.first() {
                let name = file.name();
                st_a.set(format!("Reading {name}..."));
                match read_file_bytes(file).await {
                    Ok(bytes) => match ggb_to_json(&bytes) {
                        Ok((js, m)) => {
                            ggb_name.set(name.clone());
                            json_out.set(js);
                            meta.set(m);
                            st_a.set(format!("Converted {name}"));
                        }
                        Err(e) => st_a.set(format!("Error: {e}")),
                    },
                    Err(e) => st_a.set(format!("Error reading file: {e}")),
                }
            }
        });
    };

    let on_json_upload = move |evt: Event<FormData>| {
        spawn(async move {
            let files = evt.files();
            if let Some(file) = files.first() {
                match read_file_bytes(file).await {
                    Ok(bytes) => match String::from_utf8(bytes) {
                        Ok(s) => {
                            json_in.set(s);
                            st_b.set("JSON loaded.".into());
                        }
                        Err(e) => st_b.set(format!("UTF-8 error: {e}")),
                    },
                    Err(e) => st_b.set(format!("Error reading file: {e}")),
                }
            }
        });
    };

    let on_convert = move |_| {
        let json = json_in.read().clone();
        if json.trim().is_empty() {
            st_b.set("Paste JSON or upload a .json file first.".into());
            return;
        }
        match json_to_ggb(&json) {
            Ok((bytes, reps)) => {
                let n = bytes.len();
                ggb_blob.set(Some(bytes));
                repairs.set(reps.clone());
                let rep_count = reps.len();
                if rep_count == 0 {
                    st_b.set(format!("Ready: {n} bytes, nothing to repair"));
                } else {
                    st_b.set(format!("Ready: {n} bytes, {rep_count} missing parts added"));
                }
            }
            Err(e) => {
                ggb_blob.set(None);
                repairs.set(vec![]);
                st_b.set(format!("Error: {e}"));
            }
        }
    };

    let on_dl_json = move |_| {
        let json = json_out.read().clone();
        let base = ggb_name.read().trim_end_matches(".ggb").to_string();
        let fname = format!("{}.json", if base.is_empty() { "export".into() } else { base });
        if download(json.as_bytes(), &fname, "application/json").is_err() {
            st_a.set("Error: the browser refused the download".into());
        }
    };

    let on_copy = move |_| {
        let json = json_out.read().clone();
        if let Some(win) = web_sys::window() {
            let _ = win.navigator().clipboard().write_text(&json);
        }
        st_a.set("Copied to the clipboard".into());
    };

    let on_dl_ggb = move |_| {
        if let Some(b) = ggb_blob.read().as_ref()
            && download(b, "converted.ggb", "application/zip").is_err()
        {
            st_b.set("Error: the browser refused the download".into());
        }
    };

    let has_json = !json_out.read().is_empty();
    let has_ggb = ggb_blob.read().is_some();
    let err_a = st_a.read().starts_with("Error");
    let err_b = st_b.read().starts_with("Error");
    let m = meta.read().clone();
    let rep_list = repairs.read().clone();
    let has_reps = !rep_list.is_empty() && has_ggb;

    rsx! {
        document::Stylesheet { href: asset!("assets/style.scss") }
        div { class: "app",

            header { class: "app-header",
                h1 { span { class: "accent", "GGB" } " and JSON" }
                p { class: "subtitle",
                    "Turn GeoGebra files into JSON you can read and edit, and back again."
                }
            }

            div { class: "tab-bar",
                button {
                    class: if *mode.read() == 0 { "tab-btn active" } else { "tab-btn" },
                    onclick: move |_| mode.set(0),
                    "GGB to JSON"
                }
                button {
                    class: if *mode.read() == 1 { "tab-btn active" } else { "tab-btn" },
                    onclick: move |_| mode.set(1),
                    "JSON to GGB"
                }
            }
            if *mode.read() == 0 {
                div { class: "tab-section",
                    span { class: "field-label", "Upload .ggb file" }
                    div { class: "file-upload-area",
                        label { class: "file-drop-label",
                            input {
                                r#type: "file",
                                accept: ".ggb,.zip",
                                class: "file-file-input",
                                onchange: on_ggb_upload,
                            }
                            div { class: "file-drop-inner",
                                                                span { "Drop a .ggb file here, or click to browse" }
                                span { class: "file-drop-hint",
                                    ".ggb files are ZIP archives containing XML + assets"
                                }
                            }
                        }
                    }

                    if !st_a.read().is_empty() {
                        div { class: "controls-row",
                            span {
                                class: if err_a { "badge err" } else { "badge ok" },
                                "{st_a}"
                            }
                        }
                    }

                    if has_json {
                        div { class: "info-grid",
                            div { class: "info-card",
                                div { class: "info-val", "{m.xml_files}" }
                                div { class: "info-lbl", "XML files" }
                            }
                            div { class: "info-card",
                                div { class: "info-val", "{m.bin_files}" }
                                div { class: "info-lbl", "Binary assets" }
                            }
                            div { class: "info-card",
                                div { class: "info-val", "{m.elements}" }
                                div { class: "info-lbl", "Construction elems" }
                            }
                            div { class: "info-card",
                                div { class: "info-val", "{json_out.read().len()}" }
                                div { class: "info-lbl", "JSON chars" }
                            }
                        }

                        div { class: "controls-row",
                            button { onclick: on_dl_json, "Download JSON" }
                            button { onclick: on_copy,    "Copy" }
                        }

                        hr { class: "divider" }
                        span { class: "field-label", "Preview" }
                        textarea {
                            class: "json-view",
                            readonly: true,
                            value: "{json_out}",
                        }
                    }
                }
            }
            if *mode.read() == 1 {
                div { class: "tab-section",
                    span { class: "field-label", "Upload .json file (optional)" }
                    div { class: "file-upload-area",
                        label { class: "file-drop-label",
                            input {
                                r#type: "file",
                                accept: ".json",
                                class: "file-file-input",
                                onchange: on_json_upload,
                            }
                            div { class: "file-drop-inner",
                                                                span { "Drop a .json file here, or click to browse" }
                                span { class: "file-drop-hint",
                                    "JSON from the other tab, or your own"
                                }
                            }
                        }
                    }

                    span { class: "field-label", "Or paste it here" }
                    textarea {
                        class: "json-edit",
                        placeholder: "Paste JSON here",
                        value: "{json_in}",
                        oninput: move |e| json_in.set(e.value()),
                    }

                    div { class: "controls-row",
                        button { onclick: on_convert, "Convert to .ggb" }
                        if has_ggb {
                            button { onclick: on_dl_ggb, "Download .ggb" }
                        }
                        if !st_b.read().is_empty() {
                            span {
                                class: if err_b { "badge err" } else { "badge ok" },
                                "{st_b}"
                            }
                        }
                    }

                            if has_reps {
                        hr { class: "divider" }
                        details { class: "repair-details",
                            summary { class: "repair-summary",
                                "{rep_list.len()} missing parts added"
                            }
                            ul { class: "repair-list",
                                for msg in &rep_list {
                                    li { class: "repair-item", "{msg}" }
                                }
                            }
                        }
                    }
                }
            }

            footer { class: "app-footer",
                span { "Your files never leave the browser." }
            }
        }
    }
}

/// Hand the visitor a file made in the page.
fn download(data: &[u8], name: &str, mime: &str) -> Result<(), JsValue> {
    let doc = web_sys::window().and_then(|w| w.document()).ok_or("no document")?;
    let body = doc.body().ok_or("no body")?;
    let parts = js_sys::Array::of1(&js_sys::Uint8Array::from(data).into());
    let opts = web_sys::BlobPropertyBag::new();
    opts.set_type(mime);
    let blob = web_sys::Blob::new_with_u8_array_sequence_and_options(&parts, &opts)?;
    let url = web_sys::Url::create_object_url_with_blob(&blob)?;

    let link = doc.create_element("a")?;
    link.set_attribute("href", &url)?;
    link.set_attribute("download", name)?;
    body.append_child(&link)?;
    link.unchecked_ref::<web_sys::HtmlElement>().click();
    body.remove_child(&link)?;
    web_sys::Url::revoke_object_url(&url)
}
