//! DOC011 lint: value-returning non-private methods with no `<returns>`
//! tag.

use super::{backend, codes, parse};

/// DOC011 warns on documented value-returning methods, reminds on
/// `bool` returns, and stays quiet on tagged, `void`, and private
/// members.
#[test]
fn doc011_checks_returns_tags_against_return_types() {
    let source = concat!(
        "/// <summary>Container.</summary>\n",
        "public class C\n",
        "{\n",
        "    /// <summary>Returns the count.</summary>\n",
        "    public int GetCount() { int n = 0;\n return n; }\n",
        "    /// <summary>Reports readiness.</summary>\n",
        "    public bool IsReady() { int n = 1;\n return n > 0; }\n",
        "\n",
        "    /// <summary>Returns the count.</summary>\n",
        "    /// <returns>The stored count.</returns>\n",
        "    public int Tagged() { int n = 0;\n return n; }\n",
        "\n",
        "    /// <summary>Clears the count.</summary>\n",
        "    public void Reset() { }\n",
        "\n",
        "    private int Hidden() { int n = 0;\n return n; }\n",
        "}\n",
    );

    // Act.
    let parsed = parse(source);
    let doc011 = codes(&parsed, "DOC011");

    // Assert.
    assert_eq!(
        doc011,
        vec!["4:GetCount", "7:IsReady"],
        "warning and reminder findings only: {doc011:?}"
    );
    let severities: Vec<String> = backend()
        .lint(&parsed)
        .into_iter()
        .filter(|d| d.code == "DOC011")
        .map(|d| format!("{:?}:{}", d.severity, d.item_name.unwrap_or_default()))
        .collect();
    assert_eq!(
        severities,
        vec![
            "Warning:GetCount".to_string(),
            "Reminder:IsReady".to_string()
        ],
        "value returns warn, bool returns remind: {severities:?}"
    );
}

/// DOC011 treats an unmodified bodyless interface method as
/// implicitly public.
///
/// An unmodified default implementation (a body) stays
/// interface-private and stays quiet.
#[test]
fn doc011_should_warn_when_interface_method_is_bodyless() {
    let source = concat!(
        "/// <summary>Behavior.</summary>\n",
        "public interface I\n",
        "{\n",
        "    /// <summary>Gets a value.</summary>\n",
        "    int Get();\n",
        "\n",
        "    /// <summary>Default implementation.</summary>\n",
        "    int GetDefault() { int n = 0;\n return n; }\n",
        "}\n",
    );

    // Act.
    let parsed = parse(source);
    let doc011 = codes(&parsed, "DOC011");

    // Assert.
    assert_eq!(
        doc011,
        vec!["4:Get"],
        "only the bodyless method fires: {doc011:?}"
    );
}
