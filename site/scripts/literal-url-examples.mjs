// Astrok serializes GFM autolinks before Astro renders the Markdown. With an
// escaped upstream <code> example, GFM can absorb the closing tag into its URL.
export function literalUrlExamples() {
  return (tree, file) => {
    if (!String(file.value).includes('code>')) return;
    function visit(node) {
      const children = node.children ?? [];
      for (let i = 0; i < children.length; i++) {
        const child = children[i];
        if (child.type !== 'link') { visit(child); continue; }
        const before = children[i - 1], after = children[i + 1];
        const label = child.children?.length === 1 && child.children[0].type === 'text' ? child.children[0].value : undefined;
        if (!label || before?.type !== 'text' || !before.value.endsWith('<code>') || after?.type !== 'text') continue;
        const captured = label.endsWith('</code') && after.value.startsWith('>');
        if (!captured && !after.value.startsWith('</code>')) continue;
        if (child.url !== label && child.url !== 'http://' + label) continue;
        before.value = before.value.slice(0, -6);
        after.value = after.value.slice(captured ? 1 : 7);
        children[i] = {type:'inlineCode',value:captured ? label.slice(0, -6) : label};
      }
    }
    visit(tree);
  };
}
