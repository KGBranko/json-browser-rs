const vscode = require("vscode");
const { parseTree, findNodeAtLocation, getLocation } = require("jsonc-parser");

const field = (node, key) => node && findNodeAtLocation(node, [key]);
const properties = node => node?.type === "object" ? node.children ?? [] : [];

function fragmentInputs(node, names) {
    if (node.type === "object") {
        const prop = field(node, "$prop");
        if (prop?.type === "string") names.add(prop.value);
        for (const entry of properties(node)) {
            if (entry.children[1]) fragmentInputs(entry.children[1], names);
        }
    } else if (node.type === "array") {
        for (const child of node.children ?? []) fragmentInputs(child, names);
    }
}

function pageIndex(document) {
    const text = document.getText();
    const tree = parseTree(text);
    const definitions = field(tree, "fragments");
    const instances = new Map();
    if (field(tree, "version")?.value !== 1 || definitions?.type !== "object") return {instances};
    const fragments = new Map();
    for (const entry of properties(definitions)) {
        const [name, body] = entry.children;
        if (!body) continue;
        const inputs = new Set();
        fragmentInputs(body, inputs);
        fragments.set(name.value, inputs);
    }
    function visit(node) {
        if (!node) return;
        const type = field(node, "type")?.value;
        if (type === "fragment") {
            const name = field(node, "use");
            if (fragments.has(name?.value)) instances.set(node, {name, inputs: fragments.get(name.value)});
        }
        if (["container", "fragment", "disclosure", "link"].includes(type)) {
            for (const child of field(node, "children")?.children ?? []) visit(child);
        } else if (type === "repeat") {
            visit(field(node, "template"));
        } else if (type === "button") {
            let action = field(node, "onClick");
            while (field(action, "action")?.value === "confirm") action = field(action, "then");
            if (field(action, "action")?.value === "append") visit(field(action, "node"));
        }
    }
    visit(field(tree, "root"));
    return {text, tree, instances};
}

function activate(context) {
    const cache = new WeakMap();
    function index(document) {
        let current = cache.get(document);
        if (current?.version !== document.version) {
            current = {...pageIndex(document), version: document.version};
            cache.set(document, current);
        }
        return current;
    }
    const diagnostics = vscode.languages.createDiagnosticCollection("json-browser-fragments");
    function range(document, node) {
        return new vscode.Range(document.positionAt(node.offset), document.positionAt(node.offset + node.length));
    }
    function check(document) {
        if (document.languageId !== "json") return;
        const messages = [];
        for (const [node, {name, inputs}] of index(document).instances) {
            const missing = new Set(inputs);
            for (const entry of properties(field(node, "props"))) {
                const key = entry.children[0];
                missing.delete(key.value);
                if (key.value && !inputs.has(key.value)) {
                    messages.push(new vscode.Diagnostic(range(document, key), `Unknown prop ${JSON.stringify(key.value)} for fragment ${JSON.stringify(name.value)}.`));
                }
            }
            if (missing.size) {
                messages.push(new vscode.Diagnostic(range(document, name), `Missing props for ${JSON.stringify(name.value)}: ${[...missing].join(", ")}.`));
            }
        }
        diagnostics.set(document.uri, messages);
    }
    const provider = vscode.languages.registerCompletionItemProvider("json", {
        provideCompletionItems(document, position) {
            const {tree, text, instances} = index(document);
            if (!instances.size) return;
            const offset = document.offsetAt(position);
            const {path, previousNode, isAtPropertyKey} = getLocation(text, offset);
            if (!isAtPropertyKey || path.at(-2) !== "props") return;
            const node = findNodeAtLocation(tree, path.slice(0, -2));
            const use = instances.get(node);
            if (!use) return;
            const editing = previousNode?.type === "property" ? previousNode : undefined;
            const entries = properties(field(node, "props"));
            const existing = new Set(entries.filter(p => p.offset !== editing?.offset).map(p => p.children[0].value));
            const after = text.slice(editing ? editing.offset + editing.length : offset).trimStart();
            return [...use.inputs].filter(name => !existing.has(name)).map(name => {
                const item = new vscode.CompletionItem(name, vscode.CompletionItemKind.Property);
                item.detail = `Input to ${use.name.value}`;
                item.range = editing ? range(document, editing) : new vscode.Range(position, position);
                const insert = new vscode.SnippetString().appendText(JSON.stringify(name));
                if (!after.startsWith(":")) {
                    insert.appendText(': "').appendTabstop(1).appendText(after.startsWith('"') ? '",' : '"');
                }
                item.insertText = insert;
                return item;
            });
        }
    }, '"');
    const pending = new Map();
    function cancel(document) {
        clearTimeout(pending.get(document));
        pending.delete(document);
    }
    context.subscriptions.push(provider, diagnostics,
        vscode.workspace.onDidOpenTextDocument(check),
        vscode.workspace.onDidChangeTextDocument(({document}) => {
            if (document.languageId !== "json") return;
            cancel(document);
            pending.set(document, setTimeout(() => { cancel(document); check(document); }, 150));
        }),
        vscode.workspace.onDidCloseTextDocument(document => { cancel(document); diagnostics.delete(document.uri); }),
        {dispose() { for (const timer of pending.values()) clearTimeout(timer); pending.clear(); }});
    for (const document of vscode.workspace.textDocuments) check(document);
}

module.exports = {activate};
