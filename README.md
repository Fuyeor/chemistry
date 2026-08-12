# chemistry

`chemistry` is a high-performance chemical structure rendering service within the [Ф](https://www.fuyeor.com/en/) architecture. It generates on-demand SVG diagrams from SMILES strings, powered by RDKit. These diagrams are optimized for embedding in Markdown, HTML, and research platforms (social media, forums, and academic environments).

## Example Renders

| Molecule | SMILES | Structure |
| :--- | :--- | :--- |
| Ethanol | `CCO` | <img src="https://chemistry.fuyeor.net/v1/depict?smiles=CCO" width="160" /> |
| Aspirin | `CC(=O)OC1=CC=CC=C1C(=O)O` | <img src="https://chemistry.fuyeor.net/v1/depict?smiles=CC%28%3DO%29OC1%3DCC%3DCC%3DC1C%28%3DO%29O" width="160" /> |
| Caffeine | `CN1C=NC2=C1C(=O)N(C(=O)N2C)C` | <img src="https://chemistry.fuyeor.net/v1/depict?smiles=CN1C%3DNC2%3DC1C%28%3DO%29N%28C%28%3DO%29N2C%29C" width="160" /> |

## Integration

The `chemistry` API supports two primary integration scenarios.

### Scenario A: Direct Embedding

You can use direct URLs with the config parameter to customize colors. This is ideal for PDFs, GitHub, Notion, or forums where you do not have control over the underlying code.

#### 1. Fuyeor Flavored Markdown (FFM)

[FFM](https://reference.fuyeor.com/ffm/overview) provides native support for SMILES rendering. Simply use the `smiles` code block. You can test it at the [Playground](https://flavored.fuyeor.com/). For multiple images, list one SMILES string per line:

````ffm
```smiles
CCO
CC(=O)OC1=CC=CC=C1C(=O)O
```
````

#### 2. GitHub / Discourse / Common Markdown

Use standard Markdown image syntax to embed structures:

```markdown
![Aspirin](<https://chemistry.fuyeor.net/v1/depict?smiles=CC(=O)OC1=CC=CC=C1C(=O)O>)
```

#### 3. Static HTML

Embed directly using the `<img>` tag:

```html
<img
  width="300"
  alt="Aspirin"
  src="https://chemistry.fuyeor.net/v1/depict?smiles=CC(=O)OC1=CC=CC=C1C(=O)O"
/>
```

### Scenario B: JavaScript integration (customizable styling)

If you have full control over your website's source code, you can integrate chemical structure diagrams directly into the page [using JavaScript](https://reference.fuyeor.com/chemistry/integration/javascript/overview). This approach enables dynamic rendering and lets you customize visual styles through CSS custom properties.

The following example fetches the SVG from the depict endpoint and inserts it into the DOM:

```javascript
// Render SMILES chemical structure into DOM container
async function renderMolecule(smiles, containerId) {
  const url = `https://chemistry.fuyeor.net/v1/depict?smiles=${window.encodeURIComponent(smiles)}`;
  const res = await window.fetch(url);
  if (!res.ok) throw new Error(`HTTP ${res.status}`);

  const svg = await res.text();
  const container = window.document.getElementById(containerId);
  if (container) container.innerHTML = svg;
}

renderMolecule("CCO", "molecule-container").catch(window.console.error);
```

Once the SVG is injected, you can override the default atom and bond colors by targeting CSS variables. The variable names follow the pattern `--smiles-{atom}`, where `{atom}` is the **lowercase** element symbol (for example, `c` for carbon, `n` for nitrogen).

```css
:root {
  --smiles-c: #666;
  --smiles-n: #29f;
}
```

> **Security considerations**
>
> The SVG returned by the official Chemistry service is safe to use. If you have stricter security requirements, consider one of these alternatives:
>
> ● Render the structure as an `<img>` element, which completely isolates the SVG content:
>
> ```javascript
> const img = document.createElement("img");
> img.src = `https://chemistry.fuyeor.net/v1/depict?smiles=${encodeURIComponent(smiles)}`;
> ```
>
> ● Sanitize the SVG string before inserting it into the DOM. You can use the browser's built-in [Sanitizer API](https://developer.mozilla.org/en-US/docs/Web/API/Sanitizer) or a library like [DOMPurify](https://github.com/cure53/DOMPurify).

## API Reference

#### GET `/v1/depict`

Renders a chemical structure from a SMILES string or a common name.

> **Requirement:** You must provide either `smiles` or `name`, but not both.

| Parameter | Type | Required | Description |
| :--- | :--- | :--- | :--- |
| `smiles` | string | Conditional | A valid SMILES or Reaction SMILES string. |
| `name` | string | Conditional | A case-insensitive common name (e.g., `"aspirin"`, `"ethanol"`). |
| `config` | JSON | Optional | Customization for background or atom/line colors. |

For detailed information, please refer to the [API Documentation](https://reference.fuyeor.com/chemistry/apis/depict).

## License

This project is licensed under the [MIT License](./LICENSE).

It utilizes [RDKit](https://www.rdkit.org), an open-source cheminformatics library licensed under the [BSD 3-Clause License](https://github.com/rdkit/rdkit/blob/master/license.txt).
