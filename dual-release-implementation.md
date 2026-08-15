# chemistry 双轨发布流程实现报告

作者：Manus AI

## 结论

`chemistry` 已完成双轨发布流程的实现，并已在 GitHub Actions 与真实 GHCR/Release 资产上完成验证。后端提交和 RDKit 低频升级现在是两条互不干扰的发布链路：`main` 只负责构建业务镜像；`rdkit-vX.Y.Z` 只负责构建并发布 RDKit 预编译产物。

## 发布接口

| 场景 | 触发方式 | 发布接口 | 当前验证结果 |
|---|---|---|---|
| 后端业务镜像 | push 到 `main`，或手动 dispatch | `ghcr.io/fuyeor/chemistry:latest` 与 `ghcr.io/fuyeor/chemistry:sha-<commit>` | 成功；匿名 manifest 返回 HTTP 200 |
| RDKit OCI 基础镜像 | push `rdkit-vX.Y.Z` tag | `ghcr.io/fuyeor/chemistry-rdkit:<RDKit版本>`，不发布 `latest` | 成功；匿名 manifest 返回 HTTP 200 |
| 本地开发 RDKit prebuild | 同一个 `rdkit-vX.Y.Z` tag | [GitHub Release `rdkit-v2026.03.5`](https://github.com/Fuyeor/chemistry/releases/tag/rdkit-v2026.03.5) | 已发布，包含归档、manifest、SHA-256 和 OCI digest 记录 |

两个 GHCR package 均已在 Fuyeor 组织中设置为 **Public**，可以匿名拉取。组织级 Packages 权限也已启用 Public package creation；这是 GitHub 组织策略要求的前置条件。

## 代码改动

`\.github/workflows/release.yml` 现在只匹配 `rdkit-v*.*.*` tag。它从 tag 提取 RDKit 版本，使用现有 `build.sh` 构建 RDKit 2026 C++20/Ubuntu 22.04 归档，验证归档内容与 SHA-256，然后从同一份已验证归档构建 `chemistry-rdkit` OCI image。workflow 同时启用 provenance/SBOM，并把 OCI manifest digest 作为 Release asset 记录。GitHub Release 使用 draft → 上传资产 → publish 流程，并拒绝覆盖已发布的同名 Release。

`.github/workflows/ci.yml` 只监听 `main`，使用 `Dockerfile.backend` 构建后端镜像，保留 `latest` 与 commit SHA 标签，并使用独立的 BuildKit/GHA cache scope。它不创建 GitHub Release，也不重新构建 RDKit。

`Dockerfile.backend` 不再从其他仓库下载旧版 tar.gz，而是从 `ghcr.io/fuyeor/chemistry-rdkit` 复制 `/opt/rdkit`。当前依赖固定为版本 `2026.03.5` 加 OCI digest：

```text
ghcr.io/fuyeor/chemistry-rdkit:2026.03.5@sha256:c92c773bb9f13d78857a095a8691c5d79523015f4c53e67b617ae8c8c57b3d3a
```

`Dockerfile.rdkit` 仅封装已构建归档中的 `/opt/rdkit`，因此 Release tar.gz 和 OCI image 来自同一份已验证产物。README 已补充后端镜像拉取、RDKit 本地下载、tag 命名和升级/回滚说明。

## 真实验证证据

RDKit 发布 workflow `31861314614` 在 tag `rdkit-v2026.03.5` 上成功完成，运行约 10 分 32 秒。该 run 完成了 RDKit/Boost 构建、归档验证、OCI 推送和 Release 发布。Release 资产包括：

| 资产 | 用途 | 状态 |
|---|---|---|
| `rdkit_2026_03_5_ubuntu_22_04_amd64.tar.gz` | 本地开发下载的 C++/header prebuild | 已发布 |
| `rdkit_2026_03_5_manifest.txt` | 构建版本与依赖元数据 | 已发布 |
| `rdkit_2026_03_5_sha256.txt` | 归档完整性校验 | 已发布 |
| `rdkit_2026_03_5_oci.txt` | OCI image tag 与 digest | 已发布 |

后端 workflow `31871737745` 使用 commit `4221f94` 成功构建并推送业务镜像。匿名 registry 验证结果如下：

| Image reference | HTTP | Digest |
|---|---:|---|
| `ghcr.io/fuyeor/chemistry:latest` | 200 | `sha256:49b34dd63c54dd24b30e8271059086b6c9077087824fc0a9bd2e77ab9acf96ea` |
| `ghcr.io/fuyeor/chemistry:sha-4221f94` | 200 | `sha256:49b34dd63c54dd24b30e8271059086b6c9077087824fc0a9bd2e77ab9acf96ea` |
| `ghcr.io/fuyeor/chemistry-rdkit:2026.03.5` | 200 | `sha256:c92c773bb9f13d78857a095a8691c5d79523015f4c53e67b617ae8c8c57b3d3a` |

Release 中记录的 RDKit OCI digest 与 registry 实际返回的 digest 完全一致。后端 Dockerfile 已固定使用该 digest，避免未来同名 tag 被重指向后发生未审查升级。

## 使用与升级

后端部署可以直接使用：

```bash
docker pull ghcr.io/fuyeor/chemistry:latest
docker run --rm -p 30001:30001 ghcr.io/fuyeor/chemistry:latest
```

生产环境建议使用 `sha-<commit>` 标签，而不是 `latest`。本地开发者可以从 [RDKit Release](https://github.com/Fuyeor/chemistry/releases/tag/rdkit-v2026.03.5) 下载 tar.gz、manifest 和 SHA-256 文件，解压后继续使用现有 `RDKIT_DIR` 与 `LD_LIBRARY_PATH` 约定。

升级 RDKit 时，应先在 chemistry 中创建并推送新的 `rdkit-vX.Y.Z` tag。workflow 成功后，再通过普通 `main` 提交修改 `Dockerfile.backend` 的 RDKit 版本与 digest。这样 RDKit 产物发布和后端采用新依赖分别经过独立审查，并且可以通过旧的 `chemistry:sha-<commit>` 镜像回滚。

## Git 提交

实现提交均使用用户指定身份 `Fuyeor <a@fuyeor.com>`，并采用首字母大写的 Angular Conventional Commit 风格：

| Commit | Message |
|---|---|
| `ebe7e4e` | `chore: Add dual RDKit and backend publishing workflows` |
| `754d4af` | `fix: Normalize RDKit GHCR image reference` |
| `4221f94` | `fix: Pin RDKit OCI image by verified digest` |

发布 tag 使用：

```text
rdkit-v2026.03.5
```

## 注意事项

GitHub Actions run 中出现的 Node.js 20 deprecation annotation 来自当前使用的官方 action 版本兼容层，并未导致构建失败。后续可以单独升级 checkout、Buildx、login、metadata 和 build-push action 的 major/version，但不应与 RDKit 版本升级绑定在同一次变更中。
