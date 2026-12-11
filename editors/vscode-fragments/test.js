// VS Code extension-host test. See the editor completion section in JSON_FORMAT.md.
const assert = require("node:assert/strict");
const vscode = require("vscode");

async function run() {
    const page = {
        version: 1, title: "Cards",
        fragments: {card: {type: "text", text: {$prop: "title"}}},
        root: {type: "fragment", use: "card", props: {}}
    };
    const document = await vscode.workspace.openTextDocument({language: "json", content: JSON.stringify(page)});
    await vscode.extensions.getExtension("json-browser.json-browser-fragments").activate();
    const offset = document.getText().indexOf('"props":{') + '"props":{'.length;
    const cursor = document.positionAt(offset);
    const {items} = await vscode.commands.executeCommand("vscode.executeCompletionItemProvider", document.uri, cursor);
    const title = items.find(item => item.label === "title" && item.detail === "Input to card");
    assert.ok(title);
    const editor = await vscode.window.showTextDocument(document);
    await editor.insertSnippet(title.insertText, title.range);
    assert.deepEqual(JSON.parse(document.getText()).root.props, {title: ""});
    const edit = new vscode.WorkspaceEdit();
    const start = document.getText().lastIndexOf('"title"');
    edit.replace(document.uri, new vscode.Range(document.positionAt(start), document.positionAt(start + 7)), '"titel"');
    await vscode.workspace.applyEdit(edit);
    for (let attempt = 0; attempt < 50; attempt++) {
        if (vscode.languages.getDiagnostics(document.uri).some(d => d.message.includes('Unknown prop "titel"'))) return;
        await new Promise(resolve => setTimeout(resolve, 50));
    }
    assert.fail("Expected a diagnostic for the misspelled prop in the unsaved document");
}

module.exports = {run};
