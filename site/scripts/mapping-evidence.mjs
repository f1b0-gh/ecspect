/** @param {string} url @param {string} base */
export function isMappingEvidence(url, base) {
  return url.startsWith(base) && /^correspondences\/[a-f0-9]{64}\/rows\/[0-9]+\/$/.test(url.slice(base.length));
}

/** @type {import('@astrojs/markdown-remark').AstroMarkdownOptions} */
export const mappingEvidenceOptions = {
  syntaxHighlight: false,
  remarkRehype: {
    handlers: {
      code(_state, block) {
        // The parsed fence already contains the exact evidence text. A text
        // node keeps HTML escaped and preserves its newlines when serialized.
        return {
          type: 'element', tagName: 'pre', properties: { tabIndex: 0, style: 'overflow-x:auto' },
          children: [{
            type: 'element', tagName: 'code', properties: {},
            children: [{ type: 'text', value: block.value }],
          }],
        };
      },
    },
  },
};
