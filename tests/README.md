# tests

跨包测试与回归资产。

- 各包的单元测试遵循 MoonBit 约定，与代码放在一起（`*_test.mbt`）。
- 本目录用于需要跨包共享的内容：Markdown 往返语料（`fixtures/markdown/`）、
  测试 Vault（`fixtures/vaults/`）与 CLI 端到端契约测试（`cli/`）。
- 子目录在首次有真实测试资产时创建；不要把仅属单个包的测试放到这里。
- 语料与 Vault 必须能公开入库，不包含个人笔记或密钥。

规则与目录全貌见 [仓库结构、构建与 CI](../docs/noto-2.0/08-engineering.md)。
