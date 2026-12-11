"""Build the offline draft-07 editor schema. Run from any directory with Python 3."""
import json
from pathlib import Path


OUTPUT = Path(__file__).resolve().parents[1] / "schemas" / "page-v1.schema.json"


def ref(name):
    return {"$ref": "#/definitions/" + name}


def obj(properties, required=(), **rules):
    result = {"type": "object", "properties": properties, "additionalProperties": False}
    if required:
        result["required"] = list(required)
    return {**result, **rules}


def array(items, **rules):
    return {"type": "array", "items": items, **rules}


def mapping(values, **rules):
    return {"type": "object", "additionalProperties": values, **rules}


def either(*schemas):
    return {"anyOf": list(schemas)}


def described(schema, help_text):
    # Draft 7 ignores sibling keywords next to a $ref.
    base = {"allOf": [schema]} if "$ref" in schema else schema
    return {**base, "description": help_text}


STRING = {"type": "string"}
NAME = {"type": "string", "minLength": 1}
NUMBER = {"type": "number"}
POSITIVE = {"type": "number", "exclusiveMinimum": 0}
BOOL = {"type": "boolean"}
NULL = {"type": "null"}
SCALAR = {"type": ["string", "boolean", "number"]}


def node_grammar(definitions, template):
    # Emit both contexts from the same field lists. Only definitions accept
    # scalar placeholders and slots. Only caller-authored nodes can use fragments.
    prefix = "template." if template else ""

    def local(name):
        return ref(prefix + name)

    def define(name, schema):
        definitions[prefix + name] = schema
        return local(name)

    def field(schema):
        return either(schema, ref("prop")) if template else schema

    string, name, number, positive, boolean = map(field, (STRING, NAME, NUMBER, POSITIVE, BOOL))
    scalar = field(SCALAR)
    node, action, expr = map(local, ("node", "action", "expression"))
    child = node
    if template:
        # The root type of a definition is literal. Nested nodes can receive a
        # type via a scalar prop; their final shape is checked after expansion.
        dynamic_node = define("dynamicNode", {"type": "object", "required": ["type"],
                                              "properties": {"type": ref("prop")}})
        child = either(node, dynamic_node)
    children = array(either(child, ref("childSlot")) if template else child)
    read = define("binding", either(obj({"state": name}, ["state"]), obj({"item": name}, ["item"])))

    def expression_array(operator, args, minimum, rest=False):
        return array([field({"const": operator}), *args], minItems=minimum, additionalItems=rest)

    forms = [scalar, read,
             expression_array("eq", [expr, expr], 3),
             described(expression_array("nonblank", [expr], 2),
                       "True when the string contains a character other than whitespace."),
             expression_array("if", [expr, expr, expr], 4),
             expression_array("count", [name, name], 2),
             described(expression_array("any", [name, name], 2),
                       "True if the collection contains a row, optionally with the named boolean field set."),
             expression_array("has", [name, expr], 3),
             expression_array("concat", [], 1, expr)]
    define("expression", either(*forms))
    bindings = define("bindings", obj({k: either(expr, NULL) for k in ("visible", "enabled", "color", "background")}))

    size_range = define("fontSizeRange", obj({
        "upTo": either(positive, NULL), "min": positive, "max": positive, "viewportPercent": positive
    }, ["min", "max", "viewportPercent"]))
    style = define("style", obj({
        "fontSize": positive, "fontWeight": either(field({"type": "integer", "minimum": 1, "maximum": 1000}), NULL),
        "fontFamily": either(name, NULL), "lineHeight": either(positive, NULL),
        "letterSpacing": either(number, obj({"em": number}, ["em"]), NULL),
        "fluidFontSize": either(size_range, array(size_range, minItems=1, maxItems=16), NULL),
        "color": either(name, NULL), "background": either(name, NULL)
    }))
    layout = define("layout", obj({
        "direction": field({"enum": ["column", "row", "grid"]}),
        "gap": field({"type": "number", "minimum": 0}), "padding": field({"type": "number", "minimum": 0}),
        "maxWidth": described(either(positive, NULL), "Cap the content width in logical pixels."),
        "columns": either(array(positive, minItems=1, maxItems=16), NULL),
        "stackAt": described(either(positive, NULL), "Stack grid columns at or below this viewport width."),
        "alignItems": either(field({"enum": ["top", "center", "bottom"]}), NULL), "keepTogether": boolean
    }))

    destinations = {
        "target": described(name, "Jump to a heading ID in this page."),
        "href": described(name, "Open another JSON document in JSON Browser."),
        "external": described(name, "Open a website, email address, PDF or calendar file in its system app.")
    }
    one_destination = {
        "anyOf": [{"required": [key]} for key in destinations],
        "allOf": [{
            "not": {"anyOf": [{"required": pair} for pair in (
                ["target", "href"], ["target", "external"], ["href", "external"]
            )]},
            "errorMessage": "Choose one link destination: target, href or external."
        }]
    }
    inline_link = define("inlineLink", obj({"text": string, **destinations}, ["text"], **one_destination))
    common = {"id": either(name, NULL), "style": style,
              "styleRef": described(name, "Use a named style from this page."), "bindings": bindings}
    layouts = {"layout": layout, "layoutRef": described(name, "Use a named layout from this page.")}
    heading = field({"type": "integer", "minimum": 1, "maximum": 6})
    nodes = []

    def node_kind(kinds, fields, required, **rules):
        nodes.append(obj({"type": {"enum": kinds.split()}, **common, **fields}, ["type", *required], **rules))

    node_kind("text", {"text": expr, "headingLevel": heading}, ["text"])
    node_kind("container", {**layouts, "children": children, "headingLevel": heading, "label": string}, ["children"])
    node_kind("paragraph", {"runs": array(either(string, inline_link))}, ["runs"])
    node_kind("link", {"text": expr, **destinations}, ["text"], **one_destination)
    node_kind("link", {"label": string, **layouts, "children": {**children, "minItems": 1}, **destinations},
              ["label", "children"], **one_destination)
    node_kind("button", {"text": expr, "onClick": action}, ["text", "onClick"])
    node_kind("disclosure", {"summary": string, "open": boolean, **layouts, "children": children}, ["summary", "children"])
    node_kind("repeat", {"collection": name, "template": child, **layouts}, ["collection", "template"])
    node_kind("input number textarea", {"label": string, "value": read}, ["value"])
    node_kind("checkbox", {"label": string, "value": read}, ["label", "value"])
    option = obj({"value": string, "label": string}, ["value", "label"])
    node_kind("select", {"label": string, "value": read, "options": array(option, minItems=1, maxItems=64)},
              ["label", "value", "options"])
    dimension = field({"type": "number", "exclusiveMinimum": 0, "maximum": 16384})
    node_kind("image", {"source": name, "width": dimension, "height": dimension, "alt": string,
                        "responsive": boolean, "fit": field({"enum": ["contain", "cover"]})},
              ["source", "width", "height"])
    if not template:
        nodes.append(obj({
            "type": {"const": "fragment"},
            "use": described(NAME, "Name of a fragment defined on this page."),
            "props": described(mapping(SCALAR), "Supply the named scalar inputs used by the fragment's $prop placeholders."),
            "children": described(children, "Supply the nodes to insert at the fragment's $children slot.")
        }, ["type", "use"]))
    define("node", {"oneOf": nodes})

    actions = []

    def action_kind(kinds, required=None, optional=None):
        required = required or {}
        actions.append(obj({"action": {"enum": kinds.split()}, **required, **(optional or {})}, ["action", *required]))

    action_kind("resetpersisted duplicateitem removeitem")
    action_kind("focus remove", {"target": name})
    action_kind("navigate toggle toggleitem resetitem", {"path": name})
    action_kind("copytext", {"text": expr})
    action_kind("alert", {"message": expr})
    action_kind("confirm", {"message": expr, "then": action}, {"previewLabel": either(name, NULL)})
    action_kind("set setitem", {"path": name, "value": expr})
    action_kind("setmany", {"values": mapping(expr)})
    action_kind("add additem", {"path": name, "value": number})
    action_kind("moveitem", {"direction": field({"enum": ["up", "down"]})})
    action_kind("sortitems", {"collection": name, "field": name}, {"order": field({"enum": ["ascending", "descending"]})})
    action_kind("setall removeby", {"collection": name, "field": name, "value": expr})
    action_kind("insert", {"collection": name, "value": mapping(expr)}, {
        "resetState": described(array(name, uniqueItems=True),
                                "Restore these scalar state keys to their page defaults after a successful insert.")
    })
    action_kind("append", {"parent": name, "node": child})
    action_kind("request", {"method": field({"enum": ["GET", "POST"]}), "url": name, "response": mapping(name),
                            "loading": name, "error": name}, {"body": {}})
    action_kind("ex1calculate", {"module": name, "inputs": array(expr, minItems=2, maxItems=2), "output": name})
    action_kind("ex2emit", {"event": field({"const": "toggle-completed"})})
    if template:
        actions.append({"type": "object", "required": ["action"], "properties": {"action": ref("prop")}})
    define("action", {"oneOf": actions})


def build():
    definitions = {
        "prop": obj({"$prop": described(NAME, "Read this named scalar input from the fragment use.")}, ["$prop"]),
        "childSlot": obj({"$children": described({"const": True}, "Insert the caller's child nodes here, in order.")}, ["$children"])
    }
    for template in (False, True):
        node_grammar(definitions, template)
    names = array(NAME, uniqueItems=True)
    collection = obj({"key": NAME, "fields": mapping(SCALAR), "restoreDefaults": names}, ["key", "fields"])
    return {
        "$schema": "http://json-schema.org/draft-07/schema#",
        "title": "JSON Browser page (version 1)",
        "description": "Native JSON Browser page. Run json-browser --validate for page-specific checks.",
        **obj({
            "version": {"const": 1}, "title": STRING,
            "root": described(ref("node"), "The page's single root node."),
            "state": mapping(either(SCALAR, array(mapping(SCALAR)))), "collections": mapping(collection),
            "persist": {**names, "maxItems": 64}, "fonts": mapping(NAME, maxProperties=8),
            "defaultFontFamily": NAME, "colors": mapping({"type": "string", "pattern": "^#[0-9A-Fa-f]{6}$"}),
            "styles": mapping(ref("style")), "layouts": mapping(ref("layout")),
            "fragments": described(mapping(ref("template.node")), "Define reusable nodes with scalar props and optional child content.")
        }, ["version", "title", "root"]),
        "definitions": definitions
    }


if __name__ == "__main__":
    OUTPUT.parent.mkdir(parents=True, exist_ok=True)
    OUTPUT.write_text(json.dumps(build(), indent=2, ensure_ascii=False) + "\n", encoding="utf-8", newline="\n")
