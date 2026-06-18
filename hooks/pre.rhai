let backend = variable::get("gpui_backend");

let backend_id = switch backend {
    "gpui-unofficial (crates.io republish)" => "gpui-unofficial",
    "gpui-ce (community fork, git pin)" => "gpui-ce",
    _ => backend,
};

variable::set("gpui_backend_id", backend_id);
