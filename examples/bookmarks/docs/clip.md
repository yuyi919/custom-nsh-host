# 可选的本地语义搜图

默认版本通过截图的颜色、明暗、布局和比例匹配视觉词。需要用自由文本描述内容时，再启用 `clip`。模型和 ONNX Runtime 都由用户放在本机，应用不会下载文件或上传截图。首次用模型构建时 Cargo 需要获取额外依赖。

## 准备文件

使用 [Xenova/clip-vit-base-patch32 的固定版本](https://huggingface.co/Xenova/clip-vit-base-patch32/tree/6b7c523703ae26e39be4b03774966f8571c7f523)。将下面三个文件直接放在同一目录，例如 `examples/bookmarks/models/clip`。不保留远端的 `onnx/` 层级。

| 文件 | 字节数 |
| --- | ---: |
| [tokenizer.json](https://huggingface.co/Xenova/clip-vit-base-patch32/resolve/6b7c523703ae26e39be4b03774966f8571c7f523/tokenizer.json) | 2,224,119 |
| [text_model_quantized.onnx](https://huggingface.co/Xenova/clip-vit-base-patch32/resolve/6b7c523703ae26e39be4b03774966f8571c7f523/onnx/text_model_quantized.onnx) | 64,504,507 |
| [vision_model_quantized.onnx](https://huggingface.co/Xenova/clip-vit-base-patch32/resolve/6b7c523703ae26e39be4b03774966f8571c7f523/onnx/vision_model_quantized.onnx) | 89,117,001 |

文件合计约 156 MB。[加载代码](../src/clip.rs)在创建会话前验证每个文件的 SHA-256。另从 [Microsoft ONNX Runtime 1.24.4](https://github.com/microsoft/onnxruntime/releases/tag/v1.24.4) 解压同架构的 CPU 包，保留配套的动态库。只使用可信来源的运行库。

## 启动

先按[主说明](../README.md)选择含 LocalCatalog 的 Native 产物，确保后续命令使用同一宿主。以下命令从 `examples/bookmarks` 执行。示例假设 ONNX Runtime 解压在 `models/` 下。环境变量均使用绝对路径。

**Windows x64 · PowerShell**

```powershell
$env:BOOKMARK_CLIP_DIR = (Resolve-Path .\models\clip).Path
$env:ORT_DYLIB_PATH = (Resolve-Path .\models\onnxruntime-win-x64-1.24.4\lib\onnxruntime.dll).Path
node . setup --clip
node . --clip
```

**Linux x64**

```sh
export BOOKMARK_CLIP_DIR="$PWD/models/clip"
export ORT_DYLIB_PATH="$PWD/models/onnxruntime-linux-x64-1.24.4/lib/libonnxruntime.so.1.24.4"
node . setup --clip
node . --clip
```

macOS 选对应的 CPU 包，把 `ORT_DYLIB_PATH` 指向解压目录下匹配架构的 `.dylib`。推理在 Rust 进程内进行，运行时不需要 Python。

## 如何验证

新存一份有截图的网页，已有归档点一次「重新清洗」补算特征。切换「仅图像」，尝试英文短语，如 `a checkerboard pattern`。界面会标明本地 CLIP、画面属性筛选或降级原因。第一个测试直接比较棋盘图和纯色图的向量。第二个测试通过自定义宿主验证语义检索与仅 HTML 归档的排除。

```sh
cargo test --locked --features clip --bin folio-tool real_shared_projection -- --ignored --nocapture --test-threads=1
node . test --clip
```

- CPU 图像编码按比例取中间或首中尾三个方形区域，缩至 224 × 224。模型会话按次释放，额外耗时与机器有关。文本模型只在检索额外描述时加载，单次查询结束后进程即退出。空闲 TTL 管理的是宿主搜索索引。文本最多使用 77 个模型词元。
- 语义候选先按 8192 位中的 192 个活跃位召回，再用量化余弦相似度重排。明确颜色等属性优先作为过滤条件，避免仅凭语义把相似描述错当成准确颜色。
- 这是相似度排序。英文短语通常比中文更适用，画面中很小的内容、被采样跳过的区域以及页面中的精细文字都可能漏掉。查正文请使用「仅文本」或「图文混合」。
- 缺少模型、校验失败或推理不可用时，仍能保存原件、用画面词搜索和查看正文。可将 `BOOKMARK_CLIP_DIR` 指向空目录再用 `--clip` 启动，先在「仅图像」输入 `an eagle in the sky` 确认降级提示，再输入 `红色` 核对已有截图。已计算的语义码会保留。仅 HTML 的归档没有图像特征。

[返回示例](../README.md) · [决策索引](../DECISIONS.md)
