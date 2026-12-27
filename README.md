# Corpse（遗体模组）1.0.2

面向 **NCLR V2.2.0 / Horizon 2da1c007** 的独立遗体模组。玩家死亡时不再让背包散落一地：死亡位置会生成一具可交互的遗体方块，保存全部掉落物，右键打开 9×6 容器界面取回。

## 功能
- **死亡收容**：通过服务端 `living_drops` 钩子截获玩家死亡掉落（背包 36 格 + 盔甲 4 格 + 副手 1 格，最多 54 堆），取消原版散落，在死亡方块位置放置 `corpse:corpse` 遗体。
- **右键取回**：遗体带原生 `corpse:body` 方块实体与 54 格容器（`corpse:corpse` 菜单），右键打开 176×222 的 9×6 界面，可直接取回或快捷移动全部物品；物品 id、数量、耐久、附魔、自定义名称、潜影盒内容等组件原样保留（通过存档 `Items` NBT 写入并逐槽回读校验）。
- **堆叠模组兼容**：超过原版 64 的堆叠（最高 10,000,000，与 NCLR 2.2.0 堆叠上限/Stacking 模组一致）不会因容器堆叠上限被拒；写入时同步设置遗体容器堆叠上限，并在同一事务中逐槽校验，任一失败整体回滚并保留原版掉落，不吞物品。
- **安全放置**：只替换精确方块 ID 的 `minecraft:air` / `minecraft:cave_air` / `minecraft:void_air` / `minecraft:water`（禁子串）。死亡点在固体内时按“原位→上方/下方→半径 1/2 邻格”顺序找空位；掉进 `minecraft:lava` 时先在 4 格内找空气，找不到才原地替换岩浆（方块防火）。
- **遗体方块**：4px 高平躺人形自定义模型与 5 张 16×16 像素贴图（脸/头发/上衣/手臂/腿）；外形与碰撞均为 `[0,0,0,1,0.25,1]`，无隐形墙、可直接右键。硬度 1.5（空手可挖清理）、爆炸抗性 1200、`ignited_by_lava:false`、`push_reaction:IMMOVEABLE`；无创造物品（`item:false`）、空掉落表，挖掉后容器物品按引擎默认散出，不会刷出遗体方块自身。
- **标题**：方块实体设置自定义名 `遗体 · <玩家名>`；未取到名字时回退 `遗体`。

## 不接管的内容
- 经验值仍按原版掉落经验球。
- 空背包或 `keepInventory=true` 时仍会生成空遗体（54 格空容器，`遗体 · <玩家名>`），不拦截原掉落。
- 超过 54 堆的异常掉落不生成遗体，保留原版掉落。
- 空遗体不会自动清除，由玩家徒手打掉。

## 安装
把 `corpse1.0.2.hmod` 放入 NCLR 模组文件夹，在模组列表启用并重启游戏。服务端与客户端共用同一包（`side = "both"`）。

## 构建与校验
```bash
# 同源构建（staging 目录在 NCLR 2.2.0 Horizon 源码内，避免联网拉 SDK）
cd /home/user/nclr220-horizon/target/mod-build/corpse
PATH="$HOME/.cargo/bin:$PATH" /home/user/nclr220-horizon/target/debug/cargo-horizon-mod build --wasm
# 以下在项目根目录执行
python3 corpse/tools/verify_mod.py corpse1.0.2.hmod --src corpse/src/lib.rs
PATH="$HOME/.cargo/bin:$PATH" /home/user/nclr220-horizon/target/debug/cargo-horizon-mod check corpse1.0.2.hmod
/home/user/nclr220-horizon/target/fast/nclr-wasm-verify /home/user/nclr220/ios/wasm-std corpse1.0.2.hmod
```

## 目录
- `src/lib.rs`：钩子、放置搜索、容器写入、`BlockEntityPart::screen` 54 格界面布局。
- `data/corpse/`：内容方块、菜单、空掉落表。
- `assets/corpse/`：方块状态、6 部件遗体模型、5 张贴图、中英文本地化。
- `tools/gen_textures.py`：重新生成 16×16 贴图（PIL）。
- `tools/verify_mod.py`：包结构 / sha512 / SDK pin / remap / 导出 / 内容文件校验。

## 未实机验证
真机死亡触发、模型贴图显示、右键界面与堆叠物品取回、岩浆/固体内/虚空边界、联机与存档重启均未实测，详见 `records/corpse.md`。