## chemistry

`chemistry` is a service identifier in [Ф](https://www.fuyeor.com/en/) architecture, providing on-demand rendering of chemical structures from SMILES strings. Its canonical public endpoint is `chemistry.fuyeor.net`.

Built on RDKit to deliver high-performance SVG chemical diagrams for use in social, academic, and research platforms.

### API Reference

**GET `/v1/depict`**

Renders a SMILES string as a chemical structure image.

> **Note:** Must provide either `smiles` or `name`, but not both.

| Parameter | Type   | Required | Description                                                  |
| :-------- | :----- | :------- | :----------------------------------------------------------- |
| `smiles`  | string | Conditional | A valid SMILES or Reaction SMILES string. |
| `name`    | string | Conditional | A case-insensitive **English common name** (e.g., `"aspirin"`, `"ethanol"`). |
| `color`   | string | Optional | Override the stroke/atom color. Format: **Hex** (e.g., `ff0000`, `#00ff00`). Default is black. |

### Example Renders

| Molecule   | SMILES                              | Structure |
|------------|-------------------------------------|-----------|
| Aspirin    | `CC(=O)OC1=CC=CC=C1C(=O)O`          | <img src="https://chemistry.fuyeor.net/v1/depict?smiles=CC%28%3DO%29OC1%3DCC%3DCC%3DC1C%28%3DO%29O" width="160" /> |
| Caffeine   | `CN1C=NC2=C1C(=O)N(C(=O)N2C)C`      | <img src="https://chemistry.fuyeor.net/v1/depict?smiles=CN1C%3DNC2%3DC1C%28%3DO%29N%28C%28%3DO%29N2C%29C" width="160" /> |
| Ethanol    | `CCO`                               | <img src="https://chemistry.fuyeor.net/v1/depict?smiles=CCO" width="160" /> |

### License

This project is licensed under the [MIT License](./LICENSE).

It uses [RDKit](https://www.rdkit.org), an open-source cheminformatics library licensed under the [BSD 3-Clause License](https://github.com/rdkit/rdkit/blob/master/license.txt).