# Windows quick-search

Adapted from [VeloFiles ext/quick-search](https://github.com/shixiaozhong/VeloFiles/tree/ee527aaa246f99d773057d28cfbda32c8eba0fc8/ext/quick-search) under the included MIT license. Only the application scanner from apps.rs, scoring functions from matcher.rs and pinyin_util.rs are retained. The host supplies its own cache and uses the FFF workspace index. Do not replace this subset with the upstream registry, which also exposes service and elevation operations.

For updates, review the three source files against the pinned revision. Keep application enumeration separate from file matching. Run the tests in this crate and native on Windows before updating the pin.
