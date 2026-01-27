## chemistry

`chemistry` is a service identifier in [Ф](https://www.fuyeor.com/en/) architecture, providing on-demand rendering of chemical structures from SMILES strings. Its canonical public endpoint is `chemistry.fuyeor.net`.

Built on RDKit to deliver high-performance SVG chemical diagrams for use in social, academic, and research platforms.

### API Reference

**GET `/v1/depict`**

Renders a SMILES string as a chemical structure image.

| Parameter | Required | Type   | Description             |
| :-------- | :------- | :----- | :---------------------- |
| `smiles`  | Yes      | string | Valid SMILES string.    |

### License

This project is licensed under the [MIT License](./LICENSE).

It uses [RDKit](https://www.rdkit.org), an open-source cheminformatics library licensed under the [BSD 3-Clause License](https://github.com/rdkit/rdkit/blob/master/license.txt).