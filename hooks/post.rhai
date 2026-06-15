let example = variable::get("example");

file::delete("src");
file::rename(`starters/${example}`, "src");
file::delete("starters");
file::delete("README.md");

