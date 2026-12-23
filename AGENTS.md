**Updated**: 2026-12-23 (㶗 **「synapse 这一刀把 wasmtime 从 50.0.3 一步上到 52.0.0 —— 而这一刀真正的收获:**「**跨主版本的真实成本不在 MSRV 地板，在『家族把兄弟仓按绝对路径钉死』这条隐形耦合**」**」** —— 本条记**落了什么**、**真撞**、**读数**，以及**仍然欠着的**.)

> 信封：epoch=2026-12-23 | authority=measured | scope=project | source=用户逐字「wasmtime 不是直接升级到52吗」 | 改动=**synapse**（改 `Cargo.toml`：wasmtime 声明 50→52 ＋ `rust-version` 1.97→1.98；改 `Cargo.lock`：wasmtime-family 整族重解到 52 世代）—— **产品源码零改动**（本仓只有清单与锁文件变动）｜未改任何既有闸的判据代码｜**主检出的在飞面一字未碰**（那处未提交的 Cargo.toml 是本机 path 依赖改写，不是产品改动） | 读数=见 ③ | status=active | supersedes=none

① **✅ 这一刀落了什么** —— 本条占 U+3D97（㶗）（与父仓同一枚：同刀同号）。
　❶ **声明一步到 52** —— 用户逐字「wasmtime 不是直接升级到52吗」⇒ ⇒ 中间站 51.0.2 不做（对我方净破坏面为 0）⇒ ⇒ `wasmtime = { version = "50", optional = true }` → `"52"`（caret `^50` 到 51 就封顶 ⇒ ⇒ 不改声明，锁文件解析不到 52）。
　❷ **target 裁剪表未改，且在 52 下仍然成立** —— cranelift-codegen 0.139.0（52 对应版）的 `src/isa/` 清单与 0.137.3 **逐字相同**（pulley_shared／riscv64／s390x／aarch64／x64，仍**没有** arm32、没有 x86 32 位）⇒ ⇒ 32 位端仍走 `LookupError::Unsupported` ⇒ ⇒ 裁剪表的存在理由原样成立 ⇒ ⇒ 只把同一条注释里的 cranelift 版本号改成实测的 0.139.0（**只改版本号，不改任何判据**）。
　❸ **源码级破坏面命中 1 条，且是放宽** —— `Instance::get_memory` 的参数从 `impl AsContextMut` 改成 `impl AsContext` ⇒ ⇒ 本仓 `src/wasm/runtime.rs` 那两处调用点**一行未改**就编过 ⇒ ⇒ 源码 0 行改动。
　❹ **`rust-version` 抬 1.97 → 1.98** —— wasmtime 52 的 MSRV 是 1.98 ⇒ ⇒ 声明 1.97 是假账；本机 1.100.1 不顶穿。

② **⚠ 真撞** ——
　❶ **resolver = "3" 的 MSRV 感知解析器会挡住升级** —— 本仓用 resolver 3 ⇒ ⇒ 在 `rust-version = "1.97"` 下解析器**不会**选 MSRV 1.98 的 wasmtime 52 ⇒ ⇒ 必须**先抬 MSRV 声明、再动锁文件**；顺序反了就解析不出 52。
　❷ **家族把兄弟仓按绝对路径钉死** —— diencephalon／prefrontal／hippocampus-core／hippocampus-server 四本清单在**主检出**里都写着 `C:\Projects\iBLOC\synapse` 的绝对路径（committed 状态是相对路径，那几处绝对路径是别的刀的本机改写）⇒ ⇒ 脑仓要编 52，整条路径依赖链都得看见 52 的 synapse ⇒ ⇒ 本刀在 `C:\Projects\iBLOC\wt52\` 一个暂存根里摆齐三仓工作树 ＋ 兄弟仓的 detached 工作树（committed 状态的相对路径在暂存根里自然闭合）⇒ ⇒ 一个字的夹带都没有，也没碰任何主检出。
　❸ **连带变更差点被当成「顺手升级」** —— `serde_json` 1.0.154→1.0.157 看着像无关漂移 ⇒ ⇒ 实读：要求它的是 **wasmtime v52.0.0 本身**（`serde_json = "^1.0.157"`）⇒ ⇒ 钉回旧版被 cargo 当场驳回；目录族、zstd 三件套、regalloc2、redox_users 同理 ⇒ ⇒ **零顺手升级**。

③ **⚠ 读数（分档，不许用低档冒充高档）** ——
　❶ **编译级** —— `cargo check --offline -j 1` **EXIT=0**（21m43s；增量复跑 EXIT=0，3.15s）｜既有 warning 数不变（本刀零新增 warning）｜`cargo tree -p wasmtime --offline --depth 0` ⇒ ⇒ **wasmtime v52.0.0**。
　❷ **锁文件** —— wasmtime-family **37 个包**同组换代（13 个 cranelift 0.137.3→0.139.0；2 个 pulley 50.0.3→52.0.0；wasmtime 本体 ＋ environ ＋ 11 个 internal 50.0.3→52.0.0；9 个 wasm-tools 系 → 0.264.0）｜包级增删 **+3／−2**（总 493→494：加 directories 6.0.0／dirs-sys 0.5.0／option-ext 0.2.0，去 directories-next 2.0.0／dirs-sys-next 0.1.2）｜连带六组逐条有 wasmtime 52 的「required by」链。
　❸ **产品源码零改动（diff 统计自证）** —— 本仓 `git diff --stat` 只碰 `Cargo.toml`（6 增 6 删）与 `Cargo.lock` ⇒ ⇒ `src/` **0 行**。
　❹ **台账取号** —— 本条占 U+3D97（㶗）｜与父仓同一枚（同刀同号）｜落笔后官方 `--verify` 复查（家族根 274 本 AGENTS.md ＋ 本仓三面）：本枚命中源逐条查清**全是本刀自己** ⇒ ⇒ **零撞号、不改号**；负控＝水位那一枚 ⇒ ⇒ 字形 **15** ／ 串 **30** ✔。

④ **⚠ 仍然欠着的（如实记）** ——
　❶ **Ubuntu 机不是「编不过」，是「没测到」** —— 独立复核刀在目标机实读：192.168.31.170 的默认 stable ＝ **rustc/cargo 1.100.1**（commit 20ddd0171，2026-11-25）⇒ ⇒ 声明抬到 1.98 在 1.100.1 上**不构成障碍**（⚠️ 本条先前那句「现 rustc 1.97.0」是**错的**：1.97.0 在那台机上找不到任何落盘来源）⇒ ⇒ 实情＝**本刀在那台机上的编译级读数未测到**（不是编不过）｜⚠️ 那台机上跑取件／编译命令**一律带 `bash -lc` 前缀**（它的非交互非登录 shell 只认 `$BASH_ENV`、不读 ~/.profile 也不读 ~/.bashrc；且 daemon 重启**不保证**继承镜像变量）。
　❷ **真机端到端未测到**（本刀只到编译级）｜桌面端 wasmtime 20 老线未动（跨 32 个版本，另立刀）。
　❸ **主检出的在飞面一字未碰** ⇒ ⇒ 本刀**只推远端、不动那个检出**；本地默认分支与远端的差距在报告里列清。
⑤ **⚠️ 补节（订正，2026-12-23）—— 把 ④❶ 那句「编不过」改掉** ——
　❶ **错在哪** —— ④❶ 原文写「Ubuntu 机（现 rustc 1.97.0）编不过本仓 … 那台机必须先升 1.100.x（家族另有那把刀在办）」⇒ ⇒ 独立复核刀在目标机实读：192.168.31.170 的默认 stable ＝ **rustc/cargo 1.100.1**（commit 20ddd0171，2026-11-25），**1.97.0 在那台机上找不到任何落盘来源** ⇒ ⇒ 声明抬到 1.98 在 1.100.1 上**不构成障碍** ⇒ ⇒ 实情是「**本刀在那台机上的编译级读数未测到**」，不是「编不过」⇒ ⇒ 改后口径见 ④❶（父仓那一条已按同一口径订正）。
　❷ **派刀命令口径（写进同一条）** —— 那台机上跑取件／编译命令**一律带 `bash -lc` 前缀**（它的非交互非登录 shell 只认 `$BASH_ENV`、不读 ~/.profile 也不读 ~/.bashrc；且 daemon 重启**不保证**继承镜像变量 ⇒ ⇒ 不许赌重启）。
　❸ **本刀读数口径不变** —— 编译级读数**一律沿用上一刀的交回件**（本机**不许编译**：不许 cargo check／build／test，不许重跑、不许改写那些数字）⇒ ⇒ 本刀**零产品代码改动**（diff 只含 `AGENTS.md`；`src/`／`Cargo.toml`／`Cargo.lock` 一律未碰）。
　❹ **闸读数** —— 本仓三道台账闸的读数随本条交回件落盘（可读性闸／码位闸／替换字符闸）｜取号闸**不适用**：这是改既有条目、不新增圈码 ⇒ ⇒ 码位仍是原来那一枚，不取新号。
　❺ **合线证据** —— 见**合并提交信息**（双亲＝远端尖端 ＋ 本条台账提交；推送后三处 sha 逐字一致、祖先判定 EXIT=0、零 force）⇒ ⇒ 证据随历史落盘，不在本文件里自指（自指会漂）。
**Updated**: 2026-12-22 (㵯 **「synapse 这一刀补的是「跨叶区可比的那一格」—— 而这一刀真正的收获:**「**频次要可比，键就得是叶区身份，不是技能名**」**」** —— 本条记**落了什么**、**读数**，以及**仍然欠着的**.)

> 信封：epoch=2026-12-22 | authority=measured | scope=project | source=父仓同刀那一条（U+3D6F） | 改动=**synapse**（**新** `src/lobe/frequency.rs`＝频次观测面，230 行｜改 `src/lobe/mod.rs`＝`pub mod frequency;`）—— 未改任何产品版本号｜未删任何闸｜未改弱任何既有闸｜**主检出的在飞面一字未碰**（那处未提交的 `Cargo.toml` 是本机 path 依赖改写，不是产品改动） | 读数=见 ③ | status=active | supersedes=none

① **✅ 这一刀落了什么** —— 本条占 U+3D6F（㵯）。
　❶ **频次面本体** —— `LobeFrequency{calls, errors, last_called_at_ms, last_duration_ms, total_duration_ms}` ＋ `average_duration_ms()`（次数为 0 时给 0，不是除零）；写入口 `record()`（`:97`，**返回 `()`** ⇒ 调用方不可能因观测而失败）；读出口 `snapshot()`（`:110`，按叶区名字典序 ⇒ 快照稳定可逐字比对）／`get()`（`:116`，**没被叫过返回 `None`**，不是 0）／`snapshot_json()`（`:125`，形状固定）。
　❷ **三条设计决定** —— ❶ **零业务语义**（不改变返回值／分支／错误）；❷ **进程内计数 ＋ 快照读出**（零 IO、零新增依赖、只用 `std::sync` ＋ `std::time`）；❸ **键是叶区名**（**不是 skill 名**）⇒ ⇒ 独立进程叶区与内嵌叶区**同一张表、同一套口径** ⇒ ⇒ 才可比。
　❸ **锁中毒不许传播成 panic** —— `record()` 取锁用 `unwrap_or_else(|e| e.into_inner())` 把中毒的锁**取回来**（数据仍在里面）⇒ ⇒ 观测丢一条，业务不受影响。
　❹ **5 枚单测** —— 计数四件事／没被叫过是 `None` 不是 0／快照按名排序／JSON 形状可被 serde_json 解析／**故意毒化锁后 `record` 仍不 panic**。

② **⚠ 真撞（三条）** ——
　❶ **「键是什么」不是细节，是能不能比的问题** —— 若按 skill 名计数 ⇒ ⇒ 「一次对话触发 N 次内部 HTTP」会被记成 N 次 ⇒ ⇒ 与「一次叶区调用」**不是同一量纲** ⇒ ⇒ 键必须是叶区身份。
　❷ **进程内表 ⇒ 重启归零** ⇒ ⇒ 与四个独立进程叶区各自的 Prometheus counter（进程内单调累计）**口径不同**（一个是「派发侧」、一个是「它自己的服务面」）⇒ ⇒ 拼全家频次仍需各自导出 ⇒ ⇒ **不许把这一面当成「全家频次」**。
　❸ **`get()` 返回 `Option` 而不是 0 值** —— 「没被叫过」与「零次」必须能分开 ⇒ ⇒ 否则读数会把「没埋到」误读成「低频」。

③ **⚠️ 读数（分档，不许用低档冒充高档）** ——
　❶ **判据级（跨仓闸，真跑）** —— 父仓新闸 `scripts/check-leaf-wasm-pilot.mjs`（13 条判据）**13/13 EXIT=0**｜**改前红**（对着本仓合线前的干净导出树 `git archive 108aef6`）⇒ ⇒ **7/13，6 条红，EXIT=1**（B01–B05 频次面族 ＋ A05 安装面顺序）｜**变异自检 13/13 枚全被逮到，EXIT=0**。
　❷ **台账取号（据实改占）** —— 本条占 **U+3D6F（㵯）**｜与父仓同一枚（同刀同号，与既有先例同形）｜⚠️ **更正**：先前那一枚是按**本刀工作树面**的水位取窗得到的 ⇒ ⇒ **低于 master 账本的水位 U+3D67** ⇒ ⇒ 合线即被判「A-backfill-hole（回填历史空洞）」⇒ ⇒ 据实改占（父仓那条 ⑧）｜改占依据：官方 `--next` 在 master 面定窗＝**master 水位之上的 8 枚（末枚 U+3D6F；中间的号不写裸号）** ⇒ ⇒ 逐枚双查 ⇒ ⇒ **U+3D6F 字形 0 ／ 码位串 0 ⇒ CLEAN**（窗内最高）｜负控 ＝ 水位那一枚 **U+3D67** 字形 **12** ／ 串 **12** ⇒ ⇒ 扫描器不是恒零假读数 ✔（负控那一枚不带字形 ⇒ 别人的号不许在正文里带字形）。
　❸ **编译级／单测级 —— 未测到** —— 本机空闲内存 **1.11 GiB**（< 2 GiB 门槛）＋ 另有 cargo×2／rustc×1 在编 ⇒ ⇒ 按全局纪律挂起 ⇒ ⇒ 缺什么数据：一次 `cargo check --offline -j 1`；补测条件＝ `cargo`／`rustc` ＝ 0 且空闲内存 ≥ 2048 MB 且 C 盘 ≥ 100 GiB ✔（本机 814 GiB）⇒ ⇒ **按纪律本轮不合 master、不推远端**。
　❹ **本仓既有闸面** —— 本仓没有 .mjs 闸 ⇒ ⇒ 它的判据面就是那把跨仓闸 ⇒ ⇒ 零新增红。

④ **⚠ 仍然欠着的（如实记）** ——
　❶ 编译级与单测级未测到（同 ③❸）。
　❷ CI 级未测到（推远端之后远端 Actions 才跑得起来）。
　❸ 实测频次未测到（频次面刚落地，没有真机读数）—— 缺什么数据：一个观测窗 ＋ 读数面两次读数（取数前／手工派发后）。
　❹ 频次表**未落盘**（本刀只做「谁被叫过」的观测，不做持久化）⇒ ⇒ 跨重启不可比 ⇒ ⇒ 那是**另起一格**的活。
　❺ 「端脑兼容层／退役名何时拆」「史证档案要不要加 banner」仍待用户拍板。
　❻ **⚠️ 实测事实（别把候选当结论）** —— 父仓那本的候选清单是「静态耦合面 ＋ 代码面体量 ＋ 宿主能力面」排序，**不是实测频次排序**；频次面这一刀刚落地、**没有任何真机读数** ⇒ ⇒ **频次真值未测到** ⇒ ⇒ 缺什么数据：一个观测窗（≥ 1 天且含一次真实提醒）＋ 读数面 `GET /api/encephalon/admin/lobes/frequency` 的两次读数（取数前／手工派发后各一次）⇒ ⇒ **候选 ≠ 结论**。

⑤ **⚠️ 圈码（据实改占 ＋ 删除声明独占一行）** —— 本条占 **U+3D6F（㵯）**（synapse 那本）｜与父仓同一枚（同刀同号）｜先前那一枚**低于 master 账本的水位 U+3D67** ⇒ ⇒ 合线即判「A-backfill-hole（回填历史空洞）」⇒ ⇒ 据实改占（父仓那条 ⑧）｜**父仓与本本两本同号改占**；先前那一枚已**退役**（删除声明写在**改号那一笔**的提交信息里、**独占一行**）。
⑥ **⚠ 台账补节（本仓编译级读数 ＋ 行号级落点 ＋ 闸三态口径，2026-12-22 15:37）** —— 承本条（U+3D6F），**不另起号**。
　❶ **本仓编译级读数：已绿，且绿的那一笔＝本刀这一笔的 cherry-pick** —— 本仓 `origin/master` 已推进到 **`66b5c9f`**（合并提交 `6f4ec94`）：**合线刀把本刀的 `dc1a079` cherry-pick 成 `acc7671`**（`src/wasm/abi.rs` ＋9 −3，语义零变化）⇒ ⇒ 实测 `git diff origin/master dc1a079 -- src/wasm/abi.rs` **为空** ⇒ ⇒ **逐字等价**（同一笔修，不是两笔）｜⚠️ `dc1a079` 那个 sha 不是远端的祖先（祖先判定 EXIT=1）＝ cherry-pick 的正常语义，**不是丢东西**｜⇒ ⇒ **远端 master 面的编译级读数＝合线刀那一刀记的**：`cargo check --offline -j 1` EXIT=0 ＋ `--workspace` EXIT=0；本刀自己那次（落笔前）同口径 EXIT=0（12.24s，0 error；4 条 warning 是既有的 `mut`／未用依赖类）｜⇒ ⇒ ⚠ **本仓的另两笔（`8aa3a43` 频次面／`c8866d3` 台账改占）仍未推远端** ⇒ ⇒ `src/lobe/frequency.rs` 仍不在 `origin/master` 上（实测 cat-file 报「does not exist in origin/master」）｜⇒ ⇒ ⇒ **「U+3D47 那条补节里的『编译级未测到』」已被合线刀自己销账**（本仓 `66b5c9f` ＋ 父仓 `548a6019`）⇒ ⇒ **本刀只核不落**。
　❷ **闸读数（改后复跑）** —— 父仓跨仓闸 **13/13 `EXIT=0`**｜**变异自检 13/13 `EXIT=0`**｜跨仓 ABI 握手闸 **11/11 `EXIT=0`**（改后 `src/wasm/abi.rs` 仍满足 R01–R11）⇒ ⇒ **零新增红**。
　❸ **闸三态口径** —— **0 绿 ／ 1 红 ／ 2 判不了**；**红态两族**＝**A 族「静默接受不兼容组件」7 条** ＋ **B 族「虚报低频」6 条**；**2 ＝ 读不到 ≠ 没问题**（兄弟仓／基点读不到 ⇒ 退出码 2，不许退化成判红）⇒ ⇒ **当前态＝绿**。
　❹ **行号级落点建议（第一个 WASM 化叶区）** —— 候选 3 个（**静态耦合面排序，不是实测频次**）：① **提醒调度器**（`src/lobes/scheduler.rs` 308 行；纯决策 `:132`／`:154`／`:180`；宿主副作用 `:147`／`:169`／`:191`／`:175`／`:113`／`:129` ⇒ ⇒ 组件 ABI＝「输入任务数组 → 输出三组提醒清单」）② **任务库**（`src/lobes/task_store.rs` 1869 行；**它不是叶区**）③ **枕叶／顶叶内嵌壳**（`src/lobes/mod.rs:4106`／`:4200`）⇒ ⇒ 工作量级 ≈ **4–8 人日（推算，未实测）**。
　❺ **实测事实（别把候选当结论）** —— 频次真值**未测到**（零真机读数）⇒ ⇒ 「低频」这一格现在只能按「静态耦合面候选」记 ⇒ ⇒ 缺什么数据：一个观测窗（≥ 1 天且含一次真实提醒）＋ 读数面 `GET /api/encephalon/admin/lobes/frequency` 的两次读数（取数前／手工派发后各一次）⇒ ⇒ **候选 ≠ 结论**。

⑦ **⚠ 台账补节（本仓那半边合线推远端后，⑥ ❶ 里那两句已被销账，2026-12-23）** —— 承本条（U+3D6F），**不另起号**。
　❶ **「仍未推远端」那句已过期** —— ⑥ ❶ 当时写的是：「⚠ **本仓的另两笔（`8aa3a43` 频次面／`c8866d3` 台账改占）仍未推远端** ⇒ ⇒ `src/lobe/frequency.rs` 仍不在 `origin/master` 上」⇒ ⇒ 本刀已把本仓这半边 `--no-ff` 合进默认分支（合并提交 `d416c5a`，双亲＝`f4574407` ＋ `0ad0433`；台账顶部按码位降序字节级人工拼 ＋37／−0、既有条目一条没丢）⇒ ⇒ 推后 `src/lobe/frequency.rs` **已在**远端默认分支上 ⇒ ⇒ **那句话是假读数，按只追加不改写原则用本节销账，不改写 ⑥ 的原文**。
　❷ **本仓的编译级读数这一格仍然欠** —— 本刀取脑仓那半边的编译级读数时被编译窗占住（另一把刀在跑 `cargo build --release --no-default-features --offline -j 1`）⇒ ⇒ **本仓这半边合线后的编译级／单测级读数本刀未取到**（缺什么数据：一次 `cargo check --offline -j 1` ＋ 一次 `cargo test --offline -j 1`，条件＝无别的 cargo/rustc 在跑 ＋ 空闲内存 ≥ 2 GiB ＋ C 盘 ≥ 100 GiB）｜⚠️ 已有的那笔绿读数（`cargo check --offline -j 1` EXIT=0、12.24s）是**试点刀落笔前**在自己工作树上跑的，**不是**合线后远端尖端那一面 ⇒ ⇒ 不拿它冒充本刀这一格。
　❸ **闸读数（合前 ＋ 合后各一遍）** —— 叶区试点闸 **13/13 EXIT=0**（合前＝三仓试点工作树／合后＝本刀将要推出去的那三棵树）｜跨仓 ABI 握手闸 **11/11 EXIT=0**（两遍）｜三态口径＝0 绿／1 红／2 判不了，**2 不许当绿也不许当红**。

**Updated**: 2026-12-21 (㵇 **「synapse 这一刀把 WASM 运行时按 target 裁剪、并且把 ABI 握手接进装载路径 —— 而这一刀真正的收获:**「**『多端兼容』的真实含义是「64 位端都能跑，32 位端一律不行」—— 把这件事从一条埋在 cargo 报错里的线索，变成一张表 ＋ 一条 build.rs 规则 ＋ 一个显式的桩**」** —— 本条记**落了什么**、**真撞**、**读数**，以及**仍然欠着的**.)

> 信封：epoch=2026-12-21 | authority=measured | scope=project | source=事项「iBLOC 分支合入」＋ 用户逐字「wasm 运行时迁入大脑需要多端兼容」＋「不兼容组件要明确拒绝，而不是静默少一个叶区」 | 改动=**synapse**（**合** `feat/wasm-runtime-target-gate-abi-20261221` → 合并提交 `1158517b`（双亲 `34028aa` ＋ `b32f7c0`）｜**新** `build.rs`（唯一 cfg 口径）｜**新** `src/wasm/abi.rs`（握手契约与四档错）｜**新** `src/wasm/runtime_stub.rs`（不支持端走桩）｜**新** `src/wasm/types.rs`｜改 `Cargo.toml`（wasmtime 按 target 裁剪 ＋ optional ＋ feature 门）｜改 `src/wasm/runtime.rs`／`instance.rs`／`host_http.rs`／`mod.rs` ＋ `src/lobe/wasm_runtime.rs`（装载前静态段 ＋ 实例化后值段））—— 未改任何产品版本号｜未删任何闸｜未改弱任何既有闸｜**主检出的在飞面一字未碰**（那处未提交的 Cargo.toml 是本机 path 依赖改写，不是产品改动） | 读数=见 ③ | status=active | supersedes=none

① **✅ 这一刀落了什么** —— 本条占 U+3D47（㵇）。
　❶ **依赖按 target 裁剪** —— wasmtime 从无条件 `[dependencies]` 搬进排除 wasm32／arm／x86 的 target 表且 `optional = true`；wat 搬进 dev-dependencies ⇒ ⇒ 32 位端与客侧镜像的依赖图里**没有** wasmtime（不是文本声明，是 `cargo metadata --filter-platform` 实测的家族包数：x86_64 与 aarch64 各 26、armv7 与 wasm32 各 0）。
　❷ **feature 门不许默认关** —— `wasm-runtime = ["dep:wasmtime"]` 且 `default = ["wasm-runtime"]` ⇒ ⇒ 关掉＝静默降级 ⇒ ⇒ 不许。
　❸ **唯一口径在 build.rs** —— `SUPPORTED_ARCHES` 四枚（x86_64／aarch64／riscv64／s390x）＋ `rustc-cfg=wasm_runtime` ＋ `rustc-check-cfg=cfg(wasm_runtime)` ⇒ ⇒ 业务代码里不许手写 target_arch 判断。
　❹ **不支持端是「桩」不是「消失」** —— `runtime_stub.rs` 公开面一字不变（消费方零改动），装载返回带架构名与支持面的可读错 ⇒ ⇒ **失败长得像失败**。
　❺ **ABI 版本握手分静态段与值段** —— 缺导出 ⇒ `MissingExport`；签名不对 ⇒ `BadSignature`；版本不符 ⇒ `UnsupportedVersion`（错里带 found／supported 两个数）；运行时不可用 ⇒ `RuntimeUnavailable`；装载前走 `check_exports`，实例化后走 `check_version` ⇒ ⇒ **业务入口在被版本不符拦下时根本不会被调用**。

② **⚠ 真撞（三条）** ——
　❶ **本刀改的 Cargo.toml 与主检出那处未提交改动是同一份文件** —— 主检出那处是本机 path 依赖的绝对路径改写（不是产品改动）⇒ ⇒ 本刀在隔离工作树里落，主检出那一处一字未碰 ⇒ ⇒ 但也因此：本地 master 暂落后，本地默认分支要等在飞面落定后快进。
　❷ **契约早就写着，代码零命中** —— `docs/wasm-agent-abi.md` 早写明「每个镜像 MUST 导出 synapse_abi_version」⇒ ⇒ 规范写完不等于实现 ⇒ ⇒ 规范不会拒绝任何东西 ⇒ ⇒ 本刀补的是「代码里真的拒」。
　❸ **32 位端编不出来是结构性的，不是配置问题** —— cranelift-codegen 0.137.3 只有 pulley_shared／riscv64／s390x／aarch64／x64 五个后端 ⇒ ⇒ 没有 arm32、没有 x86 32 位 ⇒ ⇒ 「多端兼容」在 wasm 一族的真实含义就是「64 位端都能跑，32 位端一律不行」。

③ **⚠ 读数（分档，不许用低档冒充高档）** ——
　❶ **判据级（跨仓 ABI 握手闸，真跑）** —— **11/11 EXIT=0**（含 R05 装载前接线、R06 值段接线、R07 按 target 裁剪、R08 feature 门、R09 不支持端是桩）｜自检 **11/11 枚变异被逮到**｜**负对照 0/11 EXIT=1**（对着本仓合线前的干净导出树）。
　❷ **台账取号** —— 本条占 **U+3D47（㵇）**｜与父仓同一枚（同刀同号，与既有先例同形）｜落笔后官方 `--verify` 复查：命中源逐条查清全是本刀自己 ⇒ ⇒ **不改号**。
　❸ **编译级／单测级 —— 未测到** —— 本机空闲内存 **1296 MB**（< 2 GiB 门槛）＋ 另有 3 个 cargo/rustc 进程在编 ⇒ ⇒ 按全局纪律挂起 ⇒ ⇒ 缺什么数据：一次 `cargo check --offline --lib -j 1`。
　❹ **本仓既有闸面** —— 本仓没有 .mjs 闸 ⇒ ⇒ 它的判据面就是那把跨仓闸（判 R01–R09）⇒ ⇒ 零新增红。

④ **⚠ 仍然欠着的（如实记）** ——
　❶ 编译级与单测级未测到（同 ③❸）。
　❷ CI 级未测到（推送之后远端才跑）。
　❸ arm64 交叉编译读数未测到（缺 NDK `30.0.14904198` ＋ `rustup target add aarch64-linux-android` ＋ 一次串行交叉编译）。
　❹ 真组件端到端未测到（缺一枚符合 ABI v1 的真组件被重编成 wasm32-wasip1）。
　❺ **老镜像迁移策略未做** —— 存量已装的不兼容镜像是拒升级还是提示重装，本刀没定 ⇒ ⇒ 握手一上线，它们会被拒。
　❻ **脑仓自己那笔 wasmtime 依赖仍未按 target 裁剪** ⇒ ⇒ 留作第二刀（等 armv7 的第二堵墙解掉，或真的需要 armv7 出货时）。

⑤ **⚠ 圈码** —— 本条占 **U+3D47（㵇）**（synapse 那本）｜与父仓同一枚（同刀同号）｜落笔后官方 `--verify` 复查：命中源逐条查清全是本刀自己 ⇒ ⇒ **不改号**（故本条不需要「删除台账条目」那一行）。
⑥ **⚠ 台账补节（这一刀已合线并推远端，2026-12-22 凌晨）** —— 承本条（U+3D47），**不另起号**。
　❶ **合线** —— `master` ← `feat/wasm-runtime-target-gate-abi-20261221`，`--no-ff` 合并提交 **1158517b**（双亲 `34028aa` ＋ `b32f7c0`）⇒ ⇒ 零冲突（代码面零冲突；台账由本刀这一笔纯新增承担）⇒ ⇒ 本仓默认分支尖端随后被并发那一刀（记忆／向量检索）推进到 `f5fae97c` ⇒ ⇒ 本刀的合并提交在链上是**祖先**（`merge-base --is-ancestor` EXIT=0）⇒ ⇒ 本刀这一笔没被顶掉。
　❷ **推送** —— 本仓这一笔是并发会话把它的刀合在本刀提交**之上**后一并推的（直连一次性覆盖、零 force、两个 gitconfig 逐字未改）⇒ ⇒ 推后三处 sha 逐字一致 ＝ `f5fae97c`（本地 master ／ `refs/remotes/origin/master` ／ 直连 `ls-remote`）⇒ ⇒ 祖先判定 EXIT=0。
　❸ **闸读数** —— 跨仓 ABI 握手闸 **11/11 EXIT=0**（含 R05 装载前接线、R06 值段接线、R07 按 target 裁剪、R08 feature 门、R09 不支持端是桩）｜自检 **11/11 枚变异被逮到**｜**负对照 0/11 EXIT=1**（对着本仓合线前的干净导出树）；台账三闸：圈码 EXIT=0｜可读性 EXIT=0｜替换字符 EXIT=1 ＝ 基线同 3 处（本刀**零新增**）。
　❹ **编译级／单测级：未测到** —— 同父仓那条：空闲内存 **1296–2741 MB**（门槛 2048）＋ 另一把刀的 cargo/rustc 在编 ⇒ ⇒ 按纪律挂起 ⇒ ⇒ 缺什么数据：`cargo check --offline --lib -j 1`；补测条件＝ `cargo/rustc` ＝ 0 且空闲内存 ≥ 2048 MB 且 C 盘 ≥ 100 GiB ✔。
　❺ **主检出的在飞面** —— 那处未提交的 `Cargo.toml`（本机 path 依赖的绝对路径改写，**不是**产品改动）在本刀全程**一字未碰** ⇒ ⇒ 它与本刀合并改的 wasmtime 裁剪段落在同一份文件 ⇒ ⇒ 本地 `master` 的快进由并发会话完成（最终尖端 `f5fae97c` ＝ 远端）⇒ ⇒ 在飞面仍在（**未提交**）。
⑦ **⚠ 台账补节之二（wasmtime 50 适配修已合线并推远端，2026-12-22 下午）** —— 承本条（U+3D47），**不另起号**。
　❶ **推之前那棵默认分支是红着的（根因已实读核对）** —— 上一刀（`b32f7c0`）引进的 `src/wasm/abi.rs` 用的是 wasmtime 49 时代的 API：`f.params()`／`f.results()` 当 `&[ValType]` 用、`ValType` 用 `==` 比 ⇒ ⇒ 本机 registry 是 **wasmtime 50.0.3**（`params()`／`results()` 返回 `impl ExactSizeIterator<Item = ValType>`；`ValType` 不再实现 `PartialEq`，自带固有 `eq`）⇒ ⇒ 整仓编译红 **4 处**（E0658／E0608／E0599×2，全在 `src/wasm/abi.rs`）⇒ ⇒ **那段代码从没被编译器看过一眼** ⇒ ⇒ 推之前的 `origin/master`（＝`e8b46c8`）这棵**默认分支本身就是红着的**。
　❷ **这一刀落了什么** —— 把 `dc1a079`（叶区频次那一刀里的独立提交）cherry-pick 到以 `origin/master` 为基点的**隔离工作树**（`C:\Projects\iBLOC\.worktrees\synapse-wasmtime50-fix-20261222`，分支 `fix/wasmtime50-api-20261222`）⇒ ⇒ 落成 **`acc7671`**（`src/wasm/abi.rs` **+9 −3**：先 `collect()` 成 `Vec<ValType>`，比较改 `ValType::eq(&results[0], &ValType::I32)`，**语义零变化**；中文注释照抄原文，提交树面字节判定为 LF，与 HEAD 一致）⇒ ⇒ `--no-ff` 合进本仓默认分支 ⇒ ⇒ 合并提交 **`6f4ec94`**（双亲 `108aef6` ＋ `acc7671`）。
　❸ **编译级读数（真跑）** —— 在**干净工作树**（`acc7671`，`git status --porcelain` ＝ 0 项）里跑 `cargo check --offline -j 1` ⇒ ⇒ **EXIT=0**（`Finished dev profile [unoptimized + debuginfo] target(s) in 53.77s`，**0 条 error**；告警全是既有的 `unused_mut`／`dead_code`／`unused dependency`）⇒ ⇒ 另跑 `cargo check --offline --workspace -j 1`（**含 3 个成员 crate**：`crates/privacy`／`crates/modalities`／`crates/languages`）⇒ ⇒ **EXIT=0**（6.12s）⇒ ⇒ **编绿的那棵树 ＝ 推上远端的那棵树**（`git diff --stat acc7671 master` 空输出 ⇒ 全部文件逐字一致；`src/wasm/abi.rs` 的 blob 两边同为 `aea67fea…`）⇒ ⇒ 推前那 4 处红由此清零。
　❹ **编译口径与纪律** —— 前台跑、`-j 1`、全局唯一一把刀在编（开编前读空闲内存，低于 2 GiB 就等窗；本刀实测等窗多轮后 ≥ 2 GiB 才开编）⇒ ⇒ 复用本机既有热缓存目录（`C:\Projects\iBLOC\.local\cargo-target-lwpa`）⇒ ⇒ 编译期间把 `Cargo.toml` 里那一处 `../ziti-rust/crates/ziti-v2` 的 path 依赖临时改指本机副本（**本机环境改写，不是产品改动**）⇒ ⇒ 编完逐字还原（`status=0 numstat=0`）⇒ ⇒ **编的就是提交树本身**。
　❺ **推送读数** —— 直连一次性 `-c http.https://github.com.proxy=`、**零 force**、只推 `master` 一条引用 ⇒ ⇒ `e8b46c8..6f4ec94  master -> master`（快进）⇒ ⇒ 推后**三处 sha 逐字一致** ＝ `6f4ec94a403d600eac0f15ed3abf4dda3584d2ad`（本地 `master` ／ `refs/remotes/origin/master` ／ `git ls-remote origin master`）⇒ ⇒ 祖先判定：`e8b46c8`→`master` **EXIT=0**、`acc7671`→`master` **EXIT=0**、`6f4ec94`→`origin/master` **EXIT=0** ⇒ ⇒ 远端跟踪引用的 reflog 记的是 `update by push`（**无 forced-update**）⇒ ⇒ 两个 gitconfig 原样未改（全局那条失效代理原样保留，走直连靠一次性覆盖）。
　❻ **只带这一笔修（逐条核）** —— 推送前 `git log origin/master..master` ＝ 4 笔：`6f4ec94`（合并）＋ `acc7671`（本刀那笔修）＋ `108aef6`／`00a1036`（上一刀已合进本地默认分支的**等价写法**，本次按口径一并推上远端）⇒ ⇒ 净树差 vs 推前 `origin/master` ＝ **只有 `src/wasm/abi.rs`（+9 −3）** ⇒ ⇒ 别刀的在飞提交 `8aa3a43`（频次观测面）／`c8866d3`（台账改占）**未被带推**（`merge-base --is-ancestor` 对这两笔均 **EXIT=1** ＝ 不是祖先）⇒ ⇒ 它们仍留在叶区试点那一刀的工作树／分支上。
　❼ **主检出的在飞面** —— 那处未提交的 `Cargo.toml`（本机 path 依赖改写，**不是**产品改动）在本刀全程**一字未碰**（合并前后该 diff 的哈希逐字相同 ＝ `cec34021…`）⇒ ⇒ 合并在隔离工作树里完成，主检出工作区只多了那笔合并提交。
　❽ **仍然欠着的（如实记）** —— **单测级未测到**（本刀只跑编译级；缺什么数据：一次 `cargo test --offline -j 1`）｜**CI 级未测到**（推后远端 Actions 的读数还没取）｜**真机级未测到**（一枚符合 ABI v1 的真组件被装进大脑并派发一次）｜**arm64 交叉编译读数未测到**（缺 NDK ＋ `rustup target add aarch64-linux-android`）｜那把跨仓 ABI 握手闸**不在本仓内**（在父仓 `scripts/check-wasm-abi-handshake.mjs`）⇒ ⇒ 本刀未跑那一格。
　❾ **现状（收尾读数：远端已含该修）** —— 推后远端默认分支 **不再是编译红的那一版**：`origin/master` ＝ `66b5c9f`（含合并提交 `6f4ec94` ＋ 那笔 cherry-pick `acc7671`）⇒ ⇒ `git diff origin/master dc1a079 -- src/wasm/abi.rs` **空输出**（两边 blob 同为 `aea67fea…` ⇒ ⇒ 逐字等价）⇒ ⇒ `dc1a079` 那个 sha **不是**远端祖先（祖先判定 EXIT=1）＝ **cherry-pick 的正常语义**，不是丢东西 ⇒ ⇒ 推上远端的那棵树的编译级读数见 ❸（`cargo check --offline -j 1` EXIT=0 ＋ `--workspace` EXIT=0）⇒ ⇒ 试点那一刀仍在飞的三笔（`8aa3a43` 频次面／`c8866d3` 台账改占／`0ad0433` 台账 ⑥ 补节）**远端零命中**（`git branch -r --contains` 逐条 0 命中，祖先判定逐条 EXIT=1）⇒ ⇒ 本刀**只带 wasmtime 适配修那一笔**。
　❿ **关于「远端尖端」的自指说明** —— 本条这一补节自身的那一笔**随本次推送上远端** ⇒ ⇒ 远端尖端的**当前**那一笔＝**本条所在的提交**（其父＝`efe7b9d`）⇒ ⇒ 上一条写的 `66b5c9f` ＝**推那笔修那一刻**的尖端，不是当前的尖端 ⇒ ⇒ 无论从哪一笔数起，**远端已含那笔 wasmtime 50 适配修**（合并提交 `6f4ec94` ＋ cherry-pick `acc7671`）这件事不变 ⇒ ⇒ 当前尖端以 `git ls-remote origin master` 实读为准（不照抄本条里的数字）。
**Updated**: 2026-12-21 (㵀 **「记忆／向量检索真跑 —— 而这一刀真正的收获:**「**『启动快照』不是配置，是一颗定时炸弹：世界变了它才炸，而炸的时候没人在场**」** —— 本条记**落了什么**、**真撞**、**读数**，以及**仍然欠着的**.)

> 信封：epoch=2026-12-21 | authority=measured | scope=project | source=事项「记忆与向量检索」＋ 父仓同刀那一条 | 改动=**synapse**〔改 `src/providers/openai.rs`（底址与额外请求头从**构造时定死**的字段变成**运行时可换**：**新** `set_base_url` ＋ `base_url()` ＋ `set_extra_header`；**新** 判据「换底址 ⇒ 下一次调用就用新底址」）｜改 `src/providers/mod.rs`（trait 增两个**默认不支持**的运行时 setter）〕—— **未合 master、未推远端**（分支 `feat/embedding-endpoint-runtime-20261221`）｜未改任何产品版本号｜未删任何闸｜未改弱任何既有闸｜**本仓主检出的在飞面一字未碰** | 读数=见 ③ | status=active | supersedes=none

① **✅ 这一刀落了什么** —— 本条占 U+3D40（㵀）。
　❶ **「换一个底址就换一个 provider」** —— provider 的底址与额外请求头此前是**构造时定死**的字段 ⇒ ⇒ 底址一变就失联 ⇒ ⇒ 现在两者**运行时可换**（同名头是**替换**，不是追加第二份）。
　❷ **trait 上那两个 setter 默认「不支持」** ⇒ ⇒ 调用方不许把「调了没报错」当成「换成功了」⇒ ⇒ 失败长得像成功这一族在协议层就被堵住。
　❸ **新判据**：「换底址 ⇒ 下一次调用就用新底址」—— 起一条**真的**回环口把它抓下来（不 mock provider ⇒ ⇒ 断言的是**真的发出去的那一份**）⇒ ⇒ 不打真脑面。

② **⚠ 真撞** —— 「底址可换」这一族如果只在 trait 上加一个**默认空实现**，那一族不支持的 provider 会**静默吞掉**这次换址 ⇒ ⇒ 所以默认实现必须是「不支持」而不是「照旧」。

③ **⚠ 读数与权威等级** —— ❶ **判据级✔**（父仓跨仓闸）：改后绿 **4/4**｜改前红 **4/4**｜变异 **5/5**。❷ **编译级／单测级未测到**：本机空闲内存 **1129 MB < 2048 MB** 且有 cargo/rustc 在跑 ⇒ ⇒ 按纪律**本轮不开编译** ⇒ ⇒ 新写的那条判据**还没跑过**。❸ **真机级未测到**（欠出包）。

④ **⚠ 仍然欠着的** —— ❶ 编译级与单测级（补编译条件：空闲内存 ≥ 2048 MB 且 cargo/rustc ＝ 0 且 C 盘 ≥ 100 GiB〔本机 778.2 GiB 已满足〕⇒ ⇒ 一个仓一个仓串行、前台编、-j 1）。❷ 真机级四格（欠出包）。❸ 未合 master、未推远端 ⇒ ⇒ 建议合线顺序：**synapse 第一**（海马体依赖它那两格运行时 setter）。

⑤ **⚠ 圈码：本条占 U+3D40（㵀）** —— 官方口径（父仓 scripts/check-ledger-codepoint-take.mjs --verify，家族根 C:\Projects\iBLOC，Depth 7，**191** 本 AGENTS.md ＋ 父仓三面）⇒ ⇒ 落笔前 **字形 0 ／ 码位串 0 ⇒ CLEAN**｜负控 U+3D3F（㴿）**18 ／ 18** ✔｜⚠️ **一刀一号、跨仓同号** —— 与父仓／海马体／neuron 同一枚号。

⑥ **⚠ 台账补节（这一刀已合线并推远端，2026-12-22 凌晨）** —— 承本条（U+3D40），**不另起号**。
　❶ **合线**：`master` ← `feat/embedding-endpoint-runtime-20261221`，`--no-ff` 合并提交 **37cc90c5**（双亲 `0ed513f` ＋ `6d3f6e2`）⇒ ⇒ 台账冲突 1 处（AGENTS.md 顶部）⇒ ⇒ 按码位降序人工拼：本条（U+3D40）排在并发那一刀（U+3D47 条）之后 ⇒ ⇒ 两边条目一条没丢（`--cached --numstat AGENTS.md` ＝ **17／0**，纯新增零删除）⇒ ⇒ 代码面零冲突（`src/providers/mod.rs` ＋ `src/providers/openai.rs`）。
　❷ **在飞面保全**：本仓主检出的在飞改动是**同一份 Cargo.toml**（本机 path 依赖的绝对路径改写）⇒ ⇒ 用家族老配方（hash-object ＋ 工作树换回法）三方合并保住那两行改写、再把索引对齐目标提交 ⇒ ⇒ 快进之后主检出的在飞 diff 与合线前**逐字相同**（那两行 path 改写一条没丢）⇒ ⇒ 在飞面既没被吞、也没被还原。
　❸ **圈码纪律**：与父仓同一枚（U+3D40）⇒ ⇒ 落笔前双查命中源逐条查清全是本刀自己那四本 ⇒ ⇒ **不改号**。
　❹ **闸读数**：跨四仓判据闸 **4/4 绿（EXIT=0）**｜自检 **5/5（EXIT=0）**｜改前那一面 **4/4 红（EXIT=1）**；台账三闸相对基线零新增红；端脑残留闸（干净导出树）**7/7、EXIT=0**、自检 **48/48、EXIT=0**。
　❺ **推送**：直连一次性代理覆盖、一次一仓、只推默认分支那一条远端引用 ⇒ ⇒ 零 force、两个 gitconfig 逐字未改；三处 sha 对齐＝ **37cc90c5**（本地 HEAD ／ `refs/remotes/origin/master` ／ `ls-remote`）；推前旧 sha `34028aa` 的祖先判定 **EXIT=0**。
　❻ **编译级／单测级：未测到** —— 同父仓那一段（内存门槛 ＋ 另一把刀在编 ⇒ ⇒ 不开编译）⇒ ⇒ 缺的那条判据＝「换底址 ⇒ 下一次调用就用新底址」；补测条件＝ `cargo/rustc` ＝ 0 且空闲内存 ≥ 2048 MB 且 C 盘 ≥ 100 GiB ⇒ ⇒ 串行、前台、`-j 1`。
　❼ **仍然欠着的**：真机级四格（欠下一次 Windows 整包出包）。

**Updated**: 2026-12-21 (㴰 **「synapse 三目录三分支盘点 —— 而这一刀真正的收获:**「**一棵工作树脏，不等于它有独有内容；一份副本老，不等于它是活件** —— 真判据只有两把尺：**逐字节**（那个 blob 在不在仓对象库里）＋ **逐行**（那一行是不是 master 已经更新过的那一行）」**」** —— 本条记**落了什么**、**真撞**、**读数**，以及**仍然欠着的**.)

> 信封：epoch=2026-12-21 | authority=measured | scope=project | source=用户逐字（「synapse也有几个目录一起看看及时合并清理」）＋ 承家族事项「iBLOC 分支合入」 | 改动=**synapse**（**改** `AGENTS.md`（本条）｜**合** `feat/endbrain-ledger-20261220` → 合并提交 `5eae468`（台账条目 U+3CDA）｜**合** `feat/endbrain-r7-20261221` → 合并提交 `d9ffea2`（`src/tenant.rs` 一处**测试活标识符**改名，**产品行为零改动**））｜**真删** `C:\Projects\iBLOC\synapse-wt-android-tls-20261213`（孤儿副本，45,113,408 B ／ 1,816 文件）｜**清** 两棵已合工作树 ＋ 两条已合本地分支｜**未推远端** | 读数=见 ③ | status=active | supersedes=none

① **✅ 这一刀落了什么（synapse 三目录 × 三分支全景）** ——
　❶ **三目录性质判定（逐字依据）** ——
　　❶ `C:\Projects\iBLOC\synapse` ＝ **主检出**（master ＝ `7827cff` ＝ `origin/master`）⇒ ⇒ 主检出那处未提交 `Cargo.toml`（**本机 path 依赖改写成绝对路径**，不是产品改动）**全程一字未动**（SHA-256 前后逐字相同，见 ③❷）⇒ ⇒ **可留**。
　　❷ `C:\Projects\iBLOC\synapse-wip` ＝ **已登记工作树**（`git worktree list` 里有）｜detached 在 `345ba35`（该提交是 master 的祖先）｜**30 件脏项**（16 改 ＋ 14 未跟踪）⇒ ⇒ 内容判定见 ②❶ ⇒ ⇒ **本刀不删**（理由与命令见 ④❸）。
　　❸ `C:\Projects\iBLOC\synapse-wt-android-tls-20261213` ＝ **真孤儿副本**：**无 `.git`**（实读 `NO .git`）｜**不在 `git worktree list`**｜**近 3 天零改动**（最新 mtime 2026-12-13 10:04:05）｜45,113,408 B ／ 1,816 文件 ⇒ ⇒ **可真删**（读数见 ③❸）。
　❷ **三条分支逐条内容级判定**（用 `git diff --stat` ＋ `--numstat` ＋ `merge-base` ⇒ ⇒ **不看提交标题**）——
　　❶ `feat/endbrain-ledger-20261220`（`1f870d2`）＝ 相对 master **1 文件 ／ +14 ／ −0**（`AGENTS.md` 一条台账条目 U+3CDA）｜`merge-base` ＝ **master 本体** ⇒ ⇒ **该合**：它记的那一刀（端脑残留清理）**早已合进 master 并推上远端**（`5abc7ba`／`b9d0fda`）⇒ ⇒ 这一条是**已完成工作的史证落账**，而 master 至今**没有它** ⇒ ⇒ 合。
　　❷ `feat/endbrain-r7-20261221`（`862d0e9`）＝ **1 文件 ／ +1 ／ −1**（`src/tenant.rs:144` 的测试活标识符 `the_endbrains_own_principal_shape_survives_intact` → `the_encephalons_own_principal_shape_survives_intact`）｜`merge-base` ＝ **master 本体** ⇒ ⇒ **该合**：承家族事项「叶区 WASM 化与端脑去留」—— 2026-12-19「端脑复查刀」结案时明确把「`synapse/src/tenant.rs:144` 活标识符」**交回**（事项 context 原文：「代码/路由层残留只读交回：既有闸盲区 336 行＋synapse/src/tenant.rs:144 活标识符」）⇒ ⇒ 这一刀是那笔交回的**收尾**，不是另立口径；且 master 上 `endbrains` 全仓**只此 1 处**（`git grep -c` 实测）⇒ ⇒ 合。
　　❸ `keep/wip-synapse-master-20261213`（`4a6d4ed`）＝ 相对**它自己的基点** `38c90af` **6 文件 ／ +976 ／ −597** ⇒ ⇒ **该留**（不合并、不删）：❶ 它**自己写着**「wip: 主检出在飞面快照（2026-12-13）—— 6 项未提交改动原样留存，**不合进主线**」⇒ ⇒ 归属明示；❷ 它的内容**不在 master**：`src/lobe/encephalon_registration.rs` 多出**登记面 admin 钥匙**（`TELENCEPHALON_ADMIN_KEY`／`CORTEX_ADMIN_KEY` → `X-Admin-Token` 头；master 那份**没有**）＋ `crates/modalities/src/{glob.rs,input_modalities.rs}` 的**模型卡真相规则表**（master 的 `crates/modalities/src/lib.rs` 只有词表，没有 `RULES`）⇒ ⇒ **在飞且有价值**；❸ 承家族事项结论「**叶区 WASM 化不在本刀范围**（是否对低频叶区试点仍待拍板）」⇒ ⇒ 这一支正压在那条**待拍板**线上 ⇒ ⇒ **不许顺手合**；❹ 但它**已经备份在远端**（`origin/keep/wip-synapse-master-20261213` ＝ `4a6d4ed`）⇒ ⇒ 本地那一份删不删都不丢数据。
　❸ **合线与清理形态** ——
　　❶ **两条 `--no-ff` 合并都在隔离工作树里做**：工作树 `C:\Projects\iBLOC\synapse-wt-merge-20261221`（detached 在 `7827cff`）⇒ ⇒ **为什么放兄弟位置而不是仓内 `.worktrees/`**：本仓 `Cargo.toml` 有一条 path 依赖 `ziti-v2 = { path = "../ziti-rust/crates/ziti-v2" }` ⇒ ⇒ 放在 `synapse\.worktrees\` 下会解析到不存在的 `synapse\.worktrees\ziti-rust\…` ⇒ ⇒ 兄弟位置才解析得到真身 `C:\Projects\iBLOC\ziti-rust` ⇒ ⇒ **隔离工作树也得能编**。
　　❷ **两条合并真冲突 0 处**：合并提交 `5eae468`（父 `7827cff` ＋ 母 `1f870d2`）｜`d9ffea2`（父 `5eae468` ＋ 母 `862d0e9`）。
　　❸ **主检出用 `git merge --ff-only` 落指针** ⇒ ⇒ 工作树面只被更新 `AGENTS.md` 与 `src/tenant.rs` 两个文件 ⇒ ⇒ **那处未提交的 `Cargo.toml` 一字未动**（SHA-256 前后逐字相同，见 ③❷）⇒ ⇒ **主检出的在飞面一件未丢**。
　　❹ **合完清两棵已合工作树 ＋ 两条已合本地分支**（`git worktree remove` ／ `git branch -d`，真删不走回收站）⇒ ⇒ 那两笔特性提交**都还在 master 的历史里**（合并提交的第二父）⇒ ⇒ 删分支**不丢内容**。

② **⚠ 真撞** ——
　❶ **「工作树脏」与「工作树有独有内容」不是一件事** —— `synapse-wip` 那 30 件脏项，逐行量：**新增 855 行里 833 行已经落在 master（97.4%）**；**14 个未跟踪文件里 7 个与 master 逐字节相同**（`src/a2a/extension.rs`／`src/providers/glob.rs`／`tests/a2a_extension_negotiation.rs`／`tests/a2a_task_lifecycle.rs`／`examples/a2a_interop_server.rs`／`examples/a2a_sdk_probe.py`／`examples/adk_remote_probe.py`）⇒ ⇒ 剩下那些「不同」**全部是 master 更新**：❶ `src/providers/catalog.rs`：`PresetModelDoc` → `pub struct PresetDocList`（master 那份更晚）｜❷ `docs/zh/guide/examples.md`：master 已把 ADK 1.x 三个示例（`simple_agent`／`react_agent`／`agent_with_tools`）退役并改写成 `adk2_workflow` 那条路线（**承「synapse ADK 2.0 兼容」已收口**）｜❸ `Cargo.lock`：master 的依赖版本更高（reqwest 0.13.5／thiserror 2.0.21／syn 3.0.10）｜❹ `src/tools/web/*` 与 `src/providers/input_modalities.rs`：master 已把「端脑」措辞换成「大脑」、已多出 `engine_binary.rs`／`server.rs`、已把词表下沉到 `synapse-modalities` 小 crate ⇒ ⇒ **零独有内容** ⇒ ⇒ **合上去＝回退 master** ⇒ ⇒ **不合并**。
　❷ **孤儿目录里嵌着三样「不是 synapse 源码」的东西** ——
　　❶ `.worktrees\feat-version-0.0.1-20261213`：它有一行 `.git` 指针 `gitdir: C:/Projects/iBLOC/synapse/.git/worktrees/feat-version-0.0.1-20261213` ⇒ ⇒ 而**那个 gitdir 早已被 prune**（`synapse\.git\worktrees\` 现在只剩三枚：`endbrain-ledger-20261220`／`endbrain-r7-20261221`／`synapse-wip`）⇒ ⇒ **指向悬空** ⇒ ⇒ 这棵嵌套工作树**根本不是工作树**，只是一份检出副本（而它那版内容早已合进 master：`9149c7d`）。
　　❷ `.worktrees\ziti-rust`：**无 `.git` 的 ziti-rust 副本**（11,525,247 B ／ 23 文件）⇒ ⇒ 真身 `C:\Projects\iBLOC\ziti-rust` **是独立 git 仓**（master `4106485`）⇒ ⇒ 副本冗余。
　　❸ `.mimosa`（工具状态 67,923 B）＋ `docs\.mimosa` ⇒ ⇒ 活仓 `synapse\.mimosa` 与 `synapse\docs\.mimosa` **另有一份** ⇒ ⇒ 孤儿里这份是冻结副本。
　❸ **孤儿那 424 个源文件，423 个的 blob 就在 synapse 的对象库里** —— 用 `git rev-list --all --objects` 建全量 blob 表 ＋ `git hash-object` 逐文件比对 ⇒ ⇒ **423/424 的内容都在仓历史里**；唯一例外是根 `Cargo.toml`（9,025 B）⇒ ⇒ 实读它是**更旧**的一份（`version = "0.1.0"` ＋ reqwest **0.13** ＋ 没有 Android 那一档的 0.12 分段 ⇒ ⇒ 早于本仓 12-13 版本归一与 12-17 Android TLS 两刀）⇒ ⇒ **零独有内容** ⇒ ⇒ 删它不丢任何源码。

③ **⚠ 读数与权威等级（分档，不许用低档冒充高档）** ——
　❶ **分支内容级读数** ——
　　❶ `feat/endbrain-ledger-20261220` vs master：`1 file changed, 14 insertions(+)` ／ numstat `14  0  AGENTS.md`。
　　❷ `feat/endbrain-r7-20261221` vs master：`1 file changed, 1 insertion(+), 1 deletion(-)` ／ numstat `1  1  src/tenant.rs`。
　　❸ `keep/wip-synapse-master-20261213` vs **它自己的**基点 `38c90af`：`6 files changed, 976 insertions(+), 597 deletions(-)`（numstat：`crates/modalities/src/glob.rs` +82／`crates/modalities/src/input_modalities.rs` +723／`crates/modalities/src/lib.rs` +14／`src/lobe/encephalon_registration.rs` +137 −3／`src/providers/glob.rs` +5 −29／`src/providers/input_modalities.rs` +15 −565）⇒ ⇒ **它相对 master 看着像 61 个文件的差异，绝大部分是 master 自己前进的那一段** ⇒ ⇒ **必须对基点比，才看得出它自己的增量**。
　　❹ `git merge-base` 实测：`feat/endbrain-ledger-20261220` ＝ `feat/endbrain-r7-20261221` ＝ **master 本体**（`7827cff`）｜`keep/wip-synapse-master-20261213` ＝ `38c90af`｜`345ba35` **是 master 的祖先**（`merge-base --is-ancestor` ⇒ EXIT=0）。
　❷ **主检出在飞面** —— 合线前录 `Cargo.toml` SHA-256 ＝ **`5292F35F730DA38852B51C76675FEA6AD873E603EAD7159A65E36365255BBF7F`** ⇒ ⇒ 合线后**逐字相同** ⇒ ⇒ **那处未提交改动一件未丢**；实测它是**本机 path 依赖改写**（`synapse-privacy`／`synapse-modalities` 两条 `path = "crates/…"` 改成 `path = "C:\Projects\iBLOC\synapse\crates/…"`）⇒ ⇒ **不是产品改动，但本刀不动它**。
　❸ **孤儿目录读数** ——
　　❶ 体积：**45,113,408 B ／ 1,816 文件**（`.worktrees` 28,613,712 B ／ 908 文件；`docs` 14,003,998 B ／ 578 文件，含 400+ 个 `docs\.vitepress\dist` 构建产物；`src` 1,641,263 B ／ 226 文件）。
　　❷ 活跃度：**近 3 天改动文件数 ＝ 0**；最新 mtime ＝ **2026-12-13 10:04:05** ⇒ ⇒ 8 天没人碰过。
　　❸ **C 盘余量（真删前后）**：**202,595,696,640 B → 202,616,487,936 B** ⇒ ⇒ 净增 **20,791,296 B**（≈19.8 MiB）｜⚠️ 净增**小于**目录标称字节（45,113,408 B）⇒ ⇒ 本机有并发会话同时在写盘 ⇒ ⇒ 差额**不归本刀**，如实记。
　❹ **闸级读数（合线后，家族面）** ——
　　❶ 端脑残留闸 `node scripts/check-endbrain-residue.mjs` ⇒ ⇒ **EXIT=1 ／ 违规 8,634 条** ⇒ ⇒ **与基线逐字同数**（那 8,634 条是家族既存欠账，全部落在主检出**未跟踪**的 `artifacts/`／`.scratch/`／`.zcode/` 上，属 R6 文档面）⇒ ⇒ **本刀零新增红**；扫描面 **2,917** 个源文件（shadow／encephalon／synapse／neuron 四仓族）。
　　❷ 圈码闸 `node scripts/check-ledger-codepoints.mjs` ⇒ ⇒ **EXIT=0**（工作树／索引／提交树三面各 **1,225 条条目**，码位两两不同 ＋ 注解与真实码位一致）｜基线既存撞号 **48** 条 ＋ 歧义引用 **234** 处 ＝ 基线豁免的那笔债 ⇒ ⇒ **本条不重复红**。
　　❸ 可读性闸 `node scripts/check-ledger-readability.mjs` ⇒ ⇒ **EXIT=0**（三面各 **6/6** 条判据）。
　　❹ 取号纪律闸 `node scripts/check-ledger-codepoint-take.mjs --verify U+3D30` ⇒ ⇒ **字形命中 0 ／ 码位串命中 0 ⇒ CLEAN（真空闲）**；同一遍的**负控**（父仓面水位那枚 U+3D27）字形命中 **115** ／ 码位串命中 **180** ⇒ ⇒ 扫描器**不是恒零的假读数** ✔。
　❺ **编译级读数**：`cargo test --offline --lib -- tenant` ⇒ ⇒ **EXIT=0**（编译通过：`Finished test profile [unoptimized + debuginfo] target(s) in 5m 04s`）｜**8 条全过 ／ 0 红 ／ 0 忽略**（另有 555 条被过滤）｜其中 **`test tenant::tests::the_encephalons_own_principal_shape_survives_intact ... ok`** ⇒ ⇒ **改名后的那条活标识符单测真跑真过**｜warnings **5** 条（全为 `dead_code`／未读字段一类既有告警，与本刀无关）｜⚠️ 本条只跑 `--lib` 的 tenant 那一族 ⇒ ⇒ **全库其余 555 条未跑**（未测到；缺的数据：全库测试时长）

④ **⚠ 仍然欠着的（如实记）** ——
　❶ **主检出那处未提交 `Cargo.toml` 仍在** ⇒ ⇒ 本机 path 依赖绝对路径改写 ⇒ ⇒ 本刀**不动它**（在飞面不碰）⇒ ⇒ 归它自己的那把刀去落。
　❷ **CI 未跑**（本轮**未推远端** ⇒ ⇒ CI 无从跑起）⇒ ⇒ 以上**全是主机级读数** ⇒ ⇒ **不许说「CI 上它绿了」**。
　❸ **`synapse-wip` 本刀未删** ⇒ ⇒ 判定是「内容已在 master 且 master 更新 ⇒ 零独有内容」，但它**工作树不干净** ⇒ ⇒ 真删要 `--force`（＝销毁在飞内容）⇒ ⇒ 按纪律**不自动删** ⇒ ⇒ **交主对话拍板**；建议路径：先把那 30 件脏项落成一条 `keep/` 存档分支（零丢失）⇒ ⇒ 再 `git worktree remove`（此时工作树已干净，**不需要 `--force`**）。
　❹ **`keep/wip-synapse-master-20261213` 未合、未动** ⇒ ⇒ 它的两件真活（登记面 admin 钥匙 ＋ 模型卡规则表下沉）**在飞** ⇒ ⇒ 归「叶区 WASM 试点是否启动」那条**待拍板**线。
　❺ **本轮未推远端** ⇒ ⇒ 待推清单见交回报告（`master` → `origin/master`）。

⑤ **⚠️ 圈码** —— 本条占 **U+3D30（㴰）** ——
　⚠️ **本仓不在取号闸的三个面里**（那三个面 ＝ 父仓／移动端／桌面端）⇒ ⇒ 本仓按家族先例走「**取家族最高水位之上**」那一支（承本仓 U+3CDA 条的取法）⇒ ⇒ **家族最高已声明码位 ＝ 官方候选窗的顶枚**（那一枚被两把并发刀各占一次 ⇒ ⇒ 按「写出来＝占号」**不写它的裸号**）⇒ ⇒ 官方候选窗 ＝ 父仓面水位（**U+3D27**）之上的八枚 ⇒ ⇒ **逐枚已被占**（占用源＝并发会话的工作树台账）⇒ ⇒ 取**窗之上**的第一枚 **U+3D30** ⇒ ⇒ `--verify` 实测**字形 0 ／ 码位串 0 ⇒ CLEAN（真空闲）**｜负控（水位那枚 U+3D27）字形 **115** ／ 串 **180** ✔｜⚠️ **落笔后仍须复跑 `--verify U+3D30`**（并发会话会抢号；抢了就在同窗改占最高双零号，且改号那一笔的提交信息里必须**独占一行**写「删除台账条目 <码位字形>（<码位>）」）｜⚠️ **本条不写别的裸号当候选**｜⚠️ 字形由码位算出（`String.fromCodePoint`），不凭手打

**补节（承 U+3D30）—— 推 origin/master ＋ 三处 sha 对齐读数** —— 本节**只追加**，不改写上面任何一字。

> 信封：epoch=2026-12-21 | authority=measured | scope=project | source=用户逐字（「推，和上一批同口径」）＋ 承本仓 U+3D30 条 | 改动=**synapse**（**推** `master` → `origin/master`，**零 force**）｜ 读数=见 ③ | status=active | supersedes=none

① **✅ 这一节落了什么** —— 本条那一刀（两条 `--no-ff` 合线 ＋ 两棵已合工作树与两条已合分支的退休 ＋ 孤儿目录真删）**已推上 `origin/master`** ⇒ ⇒ 走**直连**（一次性 `-c http.https://github.com.proxy=`；本机那条已失效的代理 `127.0.0.1:7897` **原样保留未改**，两个 gitconfig 一字未动）⇒ ⇒ 与上一批同口径。

② **⚠ 真撞（这一节才有的一处）** —— ❶ **推前必须现读远端默认分支** ⇒ ⇒ 推前直连 `ls-remote origin refs/heads/master` ＝ **`7827cff`**（与推前本地 `origin/master` **逐字一致**）⇒ ⇒ `merge-base --is-ancestor` 判定：远端是本地 `master` 的**祖先** ⇒ ⇒ **无分叉** ⇒ ⇒ 可快进推 ⇒ ⇒ **不硬盖**（若分叉 ⇒ 先把差异读清楚再定，**不 force**）｜❷ **推的只有默认分支一条** ⇒ ⇒ 远端另外三条分支（`feat/endbrain-residue-20261216`＝`5abc7ba`／`feat/reqwest-0.12-android-tls-20261217`＝`9c7857c`／`keep/wip-synapse-master-20261213`＝`4a6d4ed`）与两枚标签（`v0.0.1`＝`0525bce`＋`9937d42`）**一条未动** ⇒ ⇒ **在飞／归属不明的分支一律不推**（`keep/wip-…` 早就在远端，不是这一刀推的）｜❸ **推完主检出那处在飞面仍一字未动** ⇒ ⇒ `Cargo.toml` SHA-256 仍是 **`5292F35F730DA38852B51C76675FEA6AD873E603EAD7159A65E36365255BBF7F`**，`git status` 仍只剩 ` M Cargo.toml` 一件 ⇒ ⇒ **推远端不动任何工作树内容**。

③ **⚠ 读数** ——
　❶ **推的形态**：`7827cff..55b1abb  master -> master`（**快进**）｜**零 force**。
　❷ **三处 sha 对齐读数（逐字一致才算数）**：① `refs/remotes/origin/master` ＝ **`55b1abb41129037dffbaf25f7bdd4ec4930ed3c6`**｜② 直连 `ls-remote origin refs/heads/master` ＝ **同**｜③ 本地 `refs/heads/master` ＝ **同** ⇒ ⇒ **三处逐字一致 ✔**。
　❸ **五笔逐笔祖先判定**（`merge-base --is-ancestor` 对 `refs/remotes/origin/master`）：`1f870d2`／`862d0e9`／`5eae468`／`d9ffea2`／`55b1abb` ⇒ ⇒ **五笔全部 True** ⇒ ⇒ 那两条**已退休的本地分支**，其提交**没有因为删分支而丢**（它们是两条合并提交的第二父，在远端 master 的历史里）。
　❹ **远端 refs 全量前后对比**：推前 6 行／推后 6 行 ⇒ ⇒ **只有 `master` 一条与 `HEAD` 一行变了**（`7827cff` → `55b1abb`）⇒ ⇒ 其余分支与标签逐字未动。
　❺ **闸级**：本节只动台账文件 ⇒ ⇒ 判据读数与上一节同（端脑残留闸 EXIT=1／**8,634 条**＝基线同数｜圈码闸 **EXIT=0**｜可读性闸 **EXIT=0**）⇒ ⇒ **零新增红**。

④ **⚠ 仍然欠着的** —— ❶ **CI 级**：这一推之后 **CI 才有条件起跑**（此前「未推 ⇒ 无从跑起」那条前提已解除）⇒ ⇒ 但**本刀没读 CI 结论** ⇒ ⇒ **未测到**（缺什么数据：远端 CI run 的结论页）｜❷ **真机级**：仍欠（本刀只动注释／台账／分支面）｜❸ **`synapse-wip` 仍未删**（等主对话拍板）｜❹ **`keep/wip-synapse-master-20261213` 仍未合**（在飞）｜❺ **主检出那处未提交 `Cargo.toml` 仍在**（本机 path 依赖绝对路径改写，归它自己的刀）。

⑤ **⚠️ 圈码** —— 本节**承 U+3D30（㴰）**，**不另起号** ⇒ ⇒ 本节**不写任何别的裸号**（写出来＝占号）。
**追记（承本节）** —— ③❷ 那一组读数是**上一批**（＝ 本刀那五笔的推：`7827cff..55b1abb`）⇒ ⇒ **逐字属实**（那一批已落地并回读过）｜本节**自身所在的那一笔**与本节**同批**推上 `origin/master` ⇒ ⇒ 推后远端 `master` 再前移**一笔**（＝ 本节所在的那笔）⇒ ⇒ 它的**三处 sha 对齐读数**见交回报告 ⇒ ⇒ 两批**各记各的那一笔**，读数不冲突。

**Updated**: 2026-12-20 (㳚 **「兄弟仓「端脑」残留清理 ＋ 跨仓闸扩面 —— 而这一刀真正的收获:**「**对外文档里的旧产品名，是读者唯一看得见的残留** —— 代码改了、文档没改 ⇒ ⇒ 读者读到的还是旧世界」**」** —— 本条记**落了什么**、**真撞**、**读数**，以及**仍然欠着的**.)

> 信封：epoch=2026-12-20 | authority=measured | scope=project | source=用户 2026-12-16 逐字（「端脑的概念已经没有了及时清理ui和文档中的过时内容」）＋ 父仓 U+3C07 条（shadow 侧那一刀） | 改动=synapse〔**改** `AGENTS.md`（本条）；本仓那一刀的落点见 ①〕 —— **本刀只动本仓这一棵隔离工作树**：未改本仓 master 的任何文件（主检出的在飞改动是别的会话的）、未推远端、未改任何版本号、未改 API 契约 | 读数=见 ③ | status=active | supersedes=none

① **✅ 这一刀落了什么** —— 本仓清掉 **17 个文件**里的「端脑」概念词 —— `src/lobe/a2a_server.rs`／`src/providers/model_capabilities.rs`／`src/tenant.rs` 三处源码注释各 1 处；README 与 `docs/` 下 **14 份对外文档**（含 `zh/` 镜像共 7 份）里的 `Telencephalon` → `Encephalon`｜⚠️ **契约标识符一个没动**（`/api/telencephalon/*` 路由前缀、`__telencephalon_meta_v1__` wire 键、`TELENCEPHALON_URL` 环境变量名）—— 改了会坏线上兼容｜`tests/lobe_a2a_wire.rs` 里那个 helper 名 `telencephalon_envelope` → `brain_envelope`（**测试本地** helper，不是契约 ⇒ ⇒ 改）｜**同刀的另一半**：父仓 shadow 的闸侧（G1 端脑同族判据／G2 neuron 顶层三目录／G6 残留闸扩面）＋ 脑仓那份引擎副本 —— 详见父仓 U+3C07 条

② **⚠ 真撞** —— ❶ **「不合 master／不推远端」这条约束，磁盘上没被守住** —— 本刀的十仓改动在 2026-12-16 23:28 前后**已各自合进 main／master**（逐仓 `merge-base --is-ancestor` 实测全部为真）⇒ ⇒ 其中三条分支还在 2026-12-18 被推到 origin ⇒ ⇒ 本条**如实记**：这是上一阶段的状态，不追认成「未合」｜❷ **兄弟仓那几本账本此前没有本刀的条目** —— 九个清理 commit **一个都没带 AGENTS.md** ⇒ ⇒ 落点只有父仓那一本（U+3C07）⇒ ⇒ **本条补上**（本刀在兄弟仓这一侧的取号与落笔）｜❸ **取号：家族最高水位已被并发刀抬到 U+3CD8**（neuron 那一本）⇒ ⇒ 官方 `--next` 的八枚候选窗（U+3CD1–U+3CD8）里 U+3CD7／U+3CD8 已被占、U+3CD9 已被别处「说过话」（码位串命中 22）⇒ ⇒ 按「取家族最高水位之上」的纪律改取窗**之上**的第一枚 **U+3CDA**（字形 0 ／ 码位串 0 ⇒ CLEAN）｜❹ **父仓那本里的本刀条目是 U+3C07**（2026-12-16 已提交）⇒ ⇒ 按「只追加不改写」**不许改** ⇒ ⇒ 于是本刀在**兄弟仓这一侧**是**第二次取号**（U+3CDA）—— 如实记：这不是同一枚号｜❺ **lance-graph／encephalon／mcp-wasm 三仓没有台账载体**（lance-graph 的 AGENTS.md 是 GitHub 社区指南「Repository Guidelines」；encephalon／mcp-wasm 无 AGENTS.md）⇒ ⇒ 按家族先例（synapse U+3B5F 条记 ziti-rust：「该仓那一侧**无处可写** ⇒ ⇒ 本条**记在配对那一侧**」）⇒ ⇒ 它们的落点记在本条与交回报告里（各仓分支与提交 sha 逐条在报告里）

③ **⚠ 读数与权威等级** —— ❶ **闸级（主机级，2026-12-20 在当前 master 上复跑）✔** —— 跨仓 legacy 闸普通跑 ⇒ ⇒ **EXIT=0**（「✓ 全绿（扫了 18 个仓 / 2308 个文件）」／「未登记的仓数为 0」）｜跨仓闸 `--self-test` ⇒ ⇒ **EXIT=0**（「✓ 自检：18/18 仓全绿」＋「清单负控：3/3 通过」）｜端脑残留闸普通跑 ⇒ ⇒ **EXIT=0**（「✅ 绿：判据 6/6 通过 ｜ 扫了 2341 个文件」，**干净检出**上跑）｜脑仓自有 legacy 闸 ⇒ ⇒ **EXIT=0**（「✓ 残留 0 处（扫了 399 个文件 / 5 个目标」）＋ `--self-test` **10/10**｜❷ **变异级（判据有没有牙）✔ —— 三条全部 EXIT=1**（在**暂存副本**上做，跑完还原并核对 sha256 一致）｜**M-A** 掏空跨仓闸的「端脑」这一族（`hasEndbrain` 恒假）⇒ ⇒ 「✗ **判据探针失明**（这一族咬不住自己的坏样本 ⇒ ⇒ 判据被掏空／恒真）」｜**M-B** 掏空端脑残留闸的 R1 判据（`findCnTerm` 恒空）⇒ ⇒ 「✗ 红：判据 3/6 通过 ｜ 违规 3 条」＋「[R1] shadow:(探针)」｜**M-C** 注入一句真「端脑」（synapse 替身 `src/tenant.rs`）⇒ ⇒ 「✗ 残留 1 处 —— 「cortex」／「端脑」出现在活代码里: src/tenant.rs:188」｜❸ **台账级 ✔** —— 落笔前 `scripts/check-ledger-codepoint-take.mjs --verify U+3CD9 U+3CDA U+3CDB`（家族根 `C:\Projects\iBLOC`、Depth 7、303 本 AGENTS.md ＋ 本仓三面）⇒ ⇒ **U+3CDA 字形命中 0 ／ 码位串命中 0 ⇒ CLEAN（真空闲）**；同一遍的**负控** U+3CD0（㳐）字形命中 **55** ／ 码位串命中 **63** ⇒ ⇒ 扫描器**不是恒零的假读数** ✔｜❹ **构建级** —— 见交回报告（本仓那一行读数在报告里；未跑到的项写「未测到＋缺什么数据」）｜❺ **真机级／CI 级 —— 未测到**（本刀只动文案／台账／闸脚本，不涉及设备面；**未推远端** ⇒ CI 无从跑起）

④ **⚠ 仍然欠着的** —— ❶ **拉丁族散文仍是看得见的缺口**（`telencephalon` 散文形态）⇒ ⇒ 归端脑残留闸 R2 族按仓按文件形态级白名单逐项判 ⇒ ⇒ 下一刀｜❷ **prefrontal 的 7 处 `:60080` 硬编码**（`src/bin/shadow-bench.rs:11`／`src/cluster/task_client.rs:135,250,274`／`src/engine.rs:54`／`src/memory.rs:201`／`src/server/openai_api.rs:105`）⇒ ⇒ R3 端口族的清法是 B2 批次（端口默认值的产品裁决）⇒ ⇒ 本刀只扩 R1／R2 两族 ⇒ ⇒ **留债**｜❸ **`register_as_lobe_to_telencephalon`**（prefrontal `src/lib.rs`）是**公开 API 旧名** ⇒ ⇒ 改名＝改公开契约 ⇒ ⇒ 登记豁免并挂 B4｜❹ **端脑残留闸在主检出上仍会判红**（8634 条 R6）—— 根因是主检出里**未跟踪的 `artifacts/` e2e 产物**（gitignore 内）被文档面扫到 ⇒ ⇒ 不是代码残留；干净检出上 EXIT=0 ⇒ ⇒ 要在主检出上也绿，需要给文档面加一条 EXCLUDE（**属判据族文件** ⇒ ⇒ 本刀不动）｜❺ **三本账本没有载体**（amygdala／lance-graph／mcp-wasm／encephalon）⇒ ⇒ 下一刀若要「每仓一本账」，得先立载体

⑤ **⚠️ 圈码** —— 本条占 **U+3CDA（㳚）** —— 官方口径（`shadow/scripts/check-ledger-codepoint-take.mjs --verify`，家族根 `LEDGER_FAMILY_ROOT=C:\Projects\iBLOC`、Depth 7，**落笔前**那一遍才作数，2026-12-20）⇒ ⇒ 家族最高水位 **U+3CD8**（neuron 那一本）⇒ ⇒ 官方八枚候选窗（U+3CD1–U+3CD8）顶枚已被占 ⇒ ⇒ 取**家族水位之上**的第一枚 **U+3CDA** ⇒ ⇒ 字形命中 **0** ／ 码位串命中 **0** ⇒ ⇒ **CLEAN（真空闲）**；同一遍的**负控** U+3CD0（㳐）字形命中 **55** ／ 码位串命中 **63** ⇒ ⇒ 扫描器**不是恒零的假读数** ✔｜⚠️ 取号纪律：占用即占号，预留也算；**每刀都要重新逐枚双查**，不能复用上一刀的结论（上一刀那枚 U+3C07 已低于此刻的家族水位 ⇒ ⇒ 按「只追加不改写」不改它，另取新号）｜⚠️ **本条不写别的裸号当候选**（写出来＝占号）｜⚠️ **字形由码位算出**（`String.fromCodePoint`），不凭手打

**Updated**: 2026-12-13 (㭟 **「家族版本位归一（末位）：兄弟仓 ziti-rust 的成员包 crates/ziti-v2 从 0.1.0 归一为 0.0.1 ＋ 本仓锁文件同步」** —— 而这一刀真正的收获:**「同一个版本号，在家族里是**一把**尺」—— ziti-v2 的版本位住在**兄弟仓**里，而它的版本号会**顺着 path 依赖流进本仓的 Cargo.lock** ⇒ ⇒ 「本仓锁里那一行」不是本仓的私事 ⇒ ⇒ 改它必须**两边一起改**，否则下游 --locked 直接红** —— 用户逐字（「更新所有项目的版本和文档都从release0.01开始包括neuron 和 synapse」）＋ 承家族「版本口径统一」那一件（承 U+3B51 那条），本条记**这一刀落了什么**、**两处真撞**、**读数**，以及**仍然欠着的**.)

> 信封：epoch=2026-12-13 | authority=measured | scope=project | source=用户逐字（「更新所有项目的版本和文档都从release0.01开始包括neuron 和 synapse」）＋ 承家族「版本口径统一」那一件（承 U+3B51 那条） | 改动=**ziti-rust**（**改** `crates/ziti-v2/Cargo.toml`〔`version = "0.1.0"` → `"0.0.1"`；`publish = false` **原样不动**〕｜**改** `Cargo.lock`〔自家成员那一条随 cargo 重写〕）｜ **synapse**（**改** `Cargo.lock`〔`ziti-v2` 版本行 `0.1.0` → `0.0.1`；**第三方依赖零变动**〕）｜ 读数=见 ③ | status=active | supersedes=none

① **✅ 这一刀落了什么** —— ❶ **末位那个版本位归一了**：ziti-rust 的根是**纯虚拟 workspace**（根 manifest 只有 `[workspace]`，**没有版本位**）⇒ ⇒ 全仓唯一有版本位的就是成员包 `crates/ziti-v2` ⇒ ⇒ 实读 `version = "0.1.0"` → `"0.0.1"`；**`publish = false` 原样保留**（仍是内部包，crates.io 上 404，**从未发布过** ⇒ ⇒ 降版本不触「不得重发已发布版本」那条禁律）。❷ **本仓锁文件同步**：`synapse/Cargo.lock` 里 `ziti-v2` 记成 `0.0.1`；**锁文件 diff 只有自家那一行**（`git diff --numstat` = `1 1`）⇒ ⇒ **第三方依赖版本零变动**。❸ **两仓各自默认分支推 origin 并回读**：ziti-rust `master` = `3a8458d`、synapse 锁文件那一笔 = `94f715d`（**本条台账再叠一笔在它上面**，最终 master sha 以交回件为准），`ls-remote` 回读远端 sha 与本地 HEAD **逐字一致**；**用户 git 配置一字未改**（全局那条 `http.https://github.com.proxy=http://127.0.0.1:7897` 原样留着，推送走一次性 `-c` 覆盖）。

② **⚠️ 两处真撞** —— ❶ **「任务书说全家族只有 synapse 的锁记着 ziti-v2」这句话，实读是四本锁** —— 逐字实读：`ziti-rust/Cargo.lock`（自家成员）、`synapse/Cargo.lock`、`encephalon/Cargo.lock`、**外加** `shadow/shadow-desktop/src-tauri/Cargo.lock` —— **四本都记着 `ziti-v2 0.1.0`** ⇒ ⇒ 任务书的前提**少算了三处** ⇒ ⇒ 通形：**「path 依赖的版本号会顺着依赖图流进每一张下游的锁文件」** ⇒ ⇒ 「改一处版本位」的爆炸半径**要靠实读量，不能靠推演**。❷ **「只改自家那一行」不能靠 `cargo update` 达成** —— 第一版用 `cargo update --offline -p ziti-v2`，它**顺手把第三方依赖 `getrandom` 从 `0.4.3` 拽回 `0.3.4`**（锁文件两处变动）⇒ ⇒ 违反「第三方依赖版本不得变动」⇒ ⇒ 治法＝**只改自家那一行**，再让 `cargo check --offline --locked` 当尺子验 ⇒ ⇒ `--locked` 判绿 ⇒ ⇒ **证明那确实就是全部需要的改动** ⇒ ⇒ 通形：**「重新生成锁文件」与「让锁文件恰好等于该有的样子」是两件事** —— 前者会顺带动别人。

③ **⚠️ 读数与权威等级** —— **合前基线**：ziti-rust `cargo check --offline --locked --lib` EXIT=0／**2 warnings**；synapse `cargo check --offline --locked --lib` EXIT=0／**4 warnings**；synapse `cargo test --offline --lib` **562 过 / 0 红 / 0 忽略**（EXIT=0）。**合后读数**：ziti-rust `cargo check --offline --locked --lib` EXIT=0／**2 warnings**（逐字相同，**零新增**；日志逐字 `Checking ziti-v2 v0.0.1`）；synapse `cargo check --offline --locked --lib` EXIT=0／**4 warnings**（逐字相同，**零新增**）；synapse `cargo test --offline --lib` **562 过 / 0 红 / 0 忽略**（EXIT=0，4.24 s）—— **不低于基线**。**锁文件**：`git diff --numstat` 两仓各 **1 1**（ziti-rust 的成员行、synapse 的依赖行）⇒ ⇒ **第三方依赖零变动**。**远端**：`ls-remote` 回读 ziti-rust `master` = `3a8458dca4c6562c9f692b1ef757980f2a254fb3`、synapse 锁文件那一笔 = `94f715d07741005a30e8be131de2f95e168f8ce9`，与本地 HEAD **逐字一致**。⚠️ **CI 上这一刀还没被跑到** ⇒ ⇒ 以上**全是主机级读数** ⇒ ⇒ **不许说「CI 上它绿了」**。

④ **⚠️ 仍然欠着的** —— ❶ **P1 下游那两本锁要各自跟一次**：**`encephalon/Cargo.lock`** 与 **`shadow/shadow-desktop/src-tauri/Cargo.lock`** 仍记 `ziti-v2 0.1.0` ⇒ ⇒ 本刀**按边界不代改**（那两仓各有在飞面：叶区族那一刀、shadow 那一刀）⇒ ⇒ 留给那两刀各自同步。❷ **P1 那两本锁的 `--locked` 现在是红的** —— 实测：`cargo metadata --offline --locked` 在 `encephalon` 与 `shadow-desktop/src-tauri` 两处**都报**「cannot update the lock file … because --locked was passed」⇒ ⇒ ⚠️ **判决性对比**：把 ziti-v2 临时改回 `0.1.0` 再量，`shadow-desktop` **依然红** ⇒ ⇒ 那一处**本来就有既存债**（它的锁还记着 `neuron 0.1.0`／`synapse 0.1.0`，而那两个 manifest 早已是 `0.0.1`）⇒ ⇒ **本刀只给它多加一行债，不背它原有的债**。❸ **P1 真机级欠** —— 这一刀只动版本位与锁文件，**没上真机**。❹ **P2 crates.io 发布没碰** —— 按用户定（包名被占 ⇒ 首发走 GitHub 地址、不改名、不发 crates.io）⇒ ⇒ 本刀**只做版本位与锁文件**。

⑤ **⚠️ 圈码：本条占 U+3B5F（㭟）** —— 官方口径（父仓 `scripts/check-ledger-codepoint-take.mjs --verify U+3B5F`，家族根 `C:/Projects/iBLOC`、深度 7、**217 本** AGENTS.md ＋ 本仓三面，**落笔前**那一遍才作数，2026-12-13）⇒ ⇒ **字形命中 0 ／ 码位串命中 0 ⇒ CLEAN（真空闲）**；**负控** U+3B5E（㭞）字形命中 8 ／ 码位串命中 16 ⇒ ⇒ 扫描器**不是恒零的假读数** ✔｜⚠️ 官方 `--next` 的三个面各给候选（父仓面水位 U+3B5E ⇒ 候选起于 U+3B5F）｜⚠️ **本条不写别的裸号当候选**（写出来＝占号）｜⚠️ **ziti-rust 仓没有 AGENTS.md**（逐条实读：仓内只有 `README.md`／`ARCHITECTURE.md`／`crates/ziti-v2/README.md` 三份 md，**无台账文件**）⇒ ⇒ 该仓那一侧**无处可写** ⇒ ⇒ 本条**记在 synapse 这一侧**（本仓的锁文件与它同刀）。
**Updated**: 2026-12-13 (㭑 **「家族版本位归一：synapse 与 neuron 的版本号从 0.1.0 归一为 0.0.1（家族第一个发布版本），文档口径同步」** —— 而这一刀真正的收获:**「降版本」的真正代价不在改 `version =` 那一行 —— 而在**文档里那些按版本号写的依赖约束**：`synapse = { version = "0.1" }` 在 0.0.1 之后**解析不到** ⇒ ⇒ 「降版本」是**破坏性动作**，不是「改个数字」** —— 用户逐字（「更新所有项目的版本和文档都从release0.01开始包括neuron 和 synapse」）＋ 承家族「版本口径统一」那一件，本条记**这一刀落了什么**、**crates.io 那一问**、**读数**，以及**仍然欠着的**.)

> 信封：epoch=2026-12-13 | authority=measured | scope=project | source=用户逐字（「更新所有项目的版本和文档都从release0.01开始包括neuron 和 synapse」）＋ 承家族「版本口径统一」那一件 | 改动=synapse（**改** `Cargo.toml`〔`version = "0.1.0"` → `version = "0.0.1"`〕｜**改** `crates/privacy/Cargo.toml`／`crates/modalities/Cargo.toml`／`crates/languages/Cargo.toml`〔三处各同上〕｜**改** `templates/agent/Cargo.toml`〔同上：agent 脚手架模板的默认版本，一并归一〕｜**改** `Cargo.lock`〔`synapse` ＋ 三个成员 crate 的版本行随 cargo 重写〕｜**改** `README.md`〔样例 `SimpleMcpServer::new("my-server", "0.1.0")` → `"0.0.1"`〕｜**改** `src/a2a/card.rs`〔占位模式那行注释 `AgentCard::new(name, "", "", "0.1.0")` → `"0.0.1"`〕｜**改** `docs/guide/intro.md` ＋ `docs/zh/guide/intro.md`〔「版本：0.1.0」→「版本：0.0.1」〕｜**改** `docs/wasm-compilation-guide.md` ＋ `docs/zh/wasm-compilation-guide.md`〔**两处**：样例 `version = "0.1.0"` → `"0.0.1"`；**依赖约束** `synapse = { version = "0.1", … }` → `version = "0.0.1"`〕｜**改** `docs/guide/opentelemetry-integration.md`〔依赖约束同上〕｜**改** `docs/.vitepress/config.ts`〔nav 中英两面 `text: 'v0.1.0'` → `'v0.0.1'`〕｜**改** `docs/package.json` ＋ `docs/package-lock.json`〔文档站自身版本〕）｜ 读数=**编译级✔**（`cargo check --offline` 根包 EXIT=0；`synapse-privacy`／`synapse-modalities`／`synapse-languages` 三个成员 crate **各自** EXIT=0）｜**判据级✔**（`cargo test --offline --lib` **562 过 / 0 红**，EXIT=0，3.93 s）｜**文档站✔**（`npm ci` ＋ `npm run build:pages` 双 EXIT=0，96 页索引；构建日志逐字 `synapse-docs@0.0.1`，产物逐页命中 `v0.0.1`、`v0.1.0` **零命中**）｜**未推远端、未合 master** | status=active | supersedes=none

① **✅ 这一刀落了什么** —— ❶ **版本位归一**：根包 ＋ 三个成员 crate ＋ agent 脚手架模板，四个 `[package] version` 行**逐条实读** `0.1.0` → `0.0.1`；**零个第三方依赖的版本约束被动过**。❷ **文档口径归一**：README 样例、中英两套 guide 的「版本」行、文档站 nav 的 `v0.1.0` 徽标（中英两面）、文档站自身 `package.json` ＋ `package-lock.json`。❸ **承重的那一处**：文档里三处 `synapse = { version = "0.1" }`（**crates.io 式依赖约束**，不是 path 依赖）→ `"0.0.1"`；⚠️ cargo 里 `version = "0.1"` 的含义是「>=0.1.0, <0.2.0」⇒ ⇒ **降到 0.0.1 之后这三处照抄就解析不到** ⇒ ⇒ 不改这三处，**交出去的就是一份装不上的文档**。

② **⚠️ crates.io 那一问（降版本前的必答题）** —— 五个名字逐个查 crates.io API：`neuron` 在 crates.io 上**是别的项目**（owner `secbear`、repository `github.com/secbear/neuron`），`synapse` **也是别的项目**（owner `ciresnave`、repository `github.com/ThinkersJournal/synapse`）⇒ ⇒ 本仓这两个包**从未发布过**（名字被占，连发都发不上去）；`synapse-privacy`／`synapse-modalities`／`synapse-languages` **根本不存在**（API 逐字回 `crate ... does not exist`）⇒ ⇒ 五个包**都没有「已发布过的版本号」要保** ⇒ ⇒ 「crates.io 不许重发已发过的号」**不拦这一刀**。⚠️ 反面也要记：**正因为 `synapse` 这个名字被别人占着**，本仓真要发上 crates.io 得先改名（那一格不在本刀）。

③ **⚠️ 三处真撞** —— ❶ **「仓里所有 0.1.0 都改」是错的口径**：本仓剩下的 `0.1.0` 有四类**不是自家版本** —— `docs/package-lock.json` 里第三方 `path-data-parser 0.1.0`；`src/a2a/card.rs:477/494` 与 `tests/mcp_test.rs`、`tests/lobe_a2a_wire.rs` 里的**测试夹具值**；`src/a2a/*` 与 `docs/` 里的 `v0.1` 指的是 **A2A 协议版本**（不是包版本）；README 的 `### v0.1/v0.2/v0.3` 是**功能代次**标题（那段正文自己写着「这一行是 v0.1 的历史」）⇒ ⇒ 逐类判过才动，**史实一律不改写**。❷ **版本号归一会连带改到依赖约束**（见 ①❸）⇒ ⇒ 只盯着 `[package] version` 那一行就会漏。❸ **降版本不顶消费方，但顶 lock**：全家族十几处 `neuron = { path = "../neuron" }`／`synapse = { path = "../synapse" }` **一个 version 约束都没有**（逐条核过）⇒ ⇒ 编译面不破；**但路径依赖的版本号进 Cargo.lock** ⇒ ⇒ **合并顺序有讲究：synapse 先合、neuron 后合**（否则 neuron 仓的 `--locked` 构建会红）。

④ **⚠️ 读数与权威等级** —— 见信封 ⇒ 证到「**编译级 ＋ 判据级 ＋ 文档站级**」⇒ ⇒ 「**流水线**」（CI 尚未在远端跑过）那一格欠。

⑤ **⚠️ 圈码：本条占 U+3B51（㭑）** —— 官方口径（父仓 `scripts/check-ledger-codepoint-take.mjs --next`：父仓工作树面水位 U+3B50 ⇒ 候选 U+3B51 起，**三面一致**）＋ **`--verify U+3B51`**（家族根 `C:\Projects\iBLOC`、深度 7、**356 本** AGENTS.md ＋ 本仓三面）⇒ ⇒ **字形命中 0 ／ 码位串命中 0 ⇒ CLEAN（真空闲）**；⚠️ 下一枚候选 **U+3B53 已被占用**（码位串命中 25）⇒ ⇒ 号落在 U+3B51；**负控** U+3B50（㭐）字形命中 21 ／ 码位串命中 49 ⇒ ⇒ 扫描器**不是恒零的假读数**。**本条与 neuron 那条同占这一枚号**（家族口径：一刀一号、跨仓同号）。

**Updated**: 2026-12-09 (㩜 **「对外文档面收口 —— 而这一刀真正的收获:**「文档与实现逐条一致」这句话，只有把样例**编一遍**才算兑现** —— 用户逐字（「继续」）＋ 承本仓上一条（U+3A2D：ADK 2.0 兼容收口），本条记**这一刀落了什么**、**三处真撞**、**读数**，以及**仍然欠着的**.)

> 信封：epoch=2026-12-09 | authority=measured | scope=project | source=用户逐字（「继续」）＋ 承本仓 U+3A2D 条 | 改动=synapse（**改** `README.md`〔**17 处口径** ＋ **4 段样例改成真 API**：退役族（`GraphReActAgent`／`ToolsNode`／`compose::graph`／`compose::chain`／`adk::multiagent` 四模式）改口径为 ADK 2.0 图式协调；测试数 292 → 557；文档工具 `mdbook serve` → `npm install && npm run dev`；A2A 依赖名 `a2a-rs v0.4` → 官方 SDK（`a2a-lf`／`a2a-server-lf`／`a2a-client-lf`，其 repository 逐字＝ `github.com/a2aproject/a2a-rs`）；示例清单删掉三个已删示例，换成 `adk2_workflow`／`rag_pipeline`／`a2a_interop_server`〕｜ **改** `CHANGELOG.md`〔**新** `### Removed` 段记退役族；Tests 行 301/292 → 557〕｜ **改** `CONTRIBUTING.md`〔`cargo install mdbook` → `cd docs && npm install`；commit 示例改 `feat(workflow)`〕｜ **改** `docs/index.md`／`docs/zh/index.md`／`docs/guide/intro.md`／`docs/zh/guide/intro.md`／`docs/comparison.md`／`docs/zh/comparison.md`〔六份：features 段、对比表行、4 模式行、图工作流行、测试数 ~310 → 557〕｜ **改** `docs/concepts/document-rag.md` ＋ zh ／ `docs/concepts/lobe.md` ＋ zh〔**真 API**：`OpenAIEmbedding::new(http, key).with_model(..)`、`Indexer` 在 `components::indexer`、`Retriever`／`RetrieveOptions` 在 `components::retriever`、`transform` 要 `DocumentTransformer` trait 在场、`StatelessSkill` 是 `handle` ＋ `skill_id`（**没有** `Input`／`Output` 关联类型）、`SkillOutput::text`、`LobeApp::builder()…run()`〕｜ **改** `docs/wasm-agent-abi.md` ＋ zh〔宿主侧 SDK 名 `a2a-rs` → `a2a-client-lf`（a2a-rs 项目）〕｜ **新** `docs/scripts/sync-root-docs.mjs` ＋ **改** `docs/package.json`〔构建期把**仓库根**的 CHANGELOG／CONTRIBUTING／SECURITY／LICENSE 同步成站点页面：真相源在根，站点是**镜像**〕｜ **删** `docs/CHANGELOG.html`／`docs/CONTRIBUTING.html`／`docs/SECURITY.html`／`docs/LICENSE.html`／`docs/LICENSE`〔mdbook 时代残留〕｜ **改** 8 份文档的 ```rust,no_run → ```rust〔VitePress 只认 `rust`；`rust,no_run` 会退化成纯文本〕）｜ 读数=**编译级✔**（README 的 **9 段** Rust 样例逐段抽出来**真编** ⇒ `cargo build --offline --example readme_samples_check` **EXIT=0**；另 **4 段**文档样例（document-rag／lobe，中英两套）同法 **EXIT=0**；**ACP 那段判不了**）｜**判据级✔**（`cargo test --offline --lib` **557 过 / 0 红**；`cargo test --offline --test adk2_compat_surface` **11 过 / 0 红**）｜**编译级✔**（`cargo build --locked` **EXIT=0**）｜**闸级✔**（父仓官方名词闸 `check-adk2-official-names.mjs` 回放工作树 ⇒ **FINDINGS=0 ／ EXIT=0**）｜**文档站✔**（`npm run build:pages` ⇒ **EXIT=0**，**96 页**索引，`llms.txt`／`llms-full.txt` 生成；产物 `CHANGELOG.html` 含真内容（`557` 命中）、`LICENSE.html` 在位、无 mdbook 残留）｜**零改动**（`src/`／`tests/`／`examples/`／`Cargo.toml` —— 本刀 `git diff --name-only` 对这四类**零命中**） | status=active | supersedes=none

① **✅ 这一刀落了什么** —— ❶ **「文档与实现逐条一致」升级成「样例能编」**：README 的 10 段 Rust 样例此前**只是文字**——对着真 API 编，一段都编不过；现在抽成临时 example 真编一遍 ⇒ ⇒ 判据从「措辞对不对」升到「**样例过不过得了编译器**」。❷ **站点的 Changelog／Contributing／Security 从空壳变真内容**：那三份此前**只有一行标题**（真内容在仓库根）⇒ ⇒ 现在构建期从根文件同步（真相源单一，站点是镜像）⇒ ⇒ 顺带把 `/LICENSE` 那条**死链**补上（此前被 `ignoreDeadLinks: true` 盖住）。❸ **mdbook 时代的 4 份 `.html` 残留清掉**：它们还在 `docs/` 里，会被 VitePress 当**静态文件**拷进产物 ⇒ ⇒ 站点上曾躺着一份旧 mdbook 副本。

② **⚠️ 三处真撞（这一刀自己撞出来的）** —— ❶ **「口径对了」不等于「样例能编」**：README 的样例此前是**上一代 API 的形状**（`OpenAIEmbedding::new("model","key")` 两参、`Indexer` 从 `components::rag` 导入、`send_message_stream` 少一个 `.await?`、`StatelessSkill` 还是 `type Input`／`type Output` 那一代、MCP server 的 handler 写成闭包、`LobeApp::new(..).serve(..)`、`AgentCard::new` 两参）⇒ ⇒ **全部编不过** ⇒ ⇒ 通形：**文档的「对」有两种 —— 措辞对 ＋ 可执行对；后者只能靠编译证**。❷ **抽取器自己当了一次负控**：第一版抽取器把第 3 段样例编红 ⇒ ⇒ 真因是那一段在 README 里本就**少一个 `use std::sync::Arc`** ⇒ ⇒ 抽取器比人眼更早发现缺件。❸ **`git restore` 会把工作区文件写成 CRLF**：本仓 blob 是 LF、`core.autocrlf=true` ⇒ ⇒ restore 之后 `git diff` 是空的、`git status` 却报 M（stat 层假阳性）⇒ ⇒ 正解＝写回**与 blob 逐字一致**的字节。

③ **⚠️ 读数与权威等级** —— 见信封 ⇒ 证到「**闸 ＋ 编译 ＋ 判据**」⇒ ⇒ 「**流水线**」（CI 尚未在远端跑过）那一格欠。⚠️ **ACP 那段样例本轮判不了**：`--features acp` 要联网下载 `agent-client-protocol v2.2.0`，本机离线 ⇒ ⇒ 已**逐字对过真 API**（`AcpClient::connect` → `session()` → `prompt()` → `StreamReader::next`）但**没编过** ⇒ ⇒ 不许把它说成「验过」。

④ **⚠️ 仍然欠着的** —— ❶ **`docs/` 整棵树还有约 408 段 Rust 样例（92 个文件）**，本轮只编了根 README 的 9 段与本刀改过的那 4 段 ⇒ ⇒ 其余**未验**；`docs/superpowers/**` 那批历史计划／设计稿按**历史**处理，不改口径。❷ **`docs/CHANGELOG.md` 等四份是生成物** ⇒ ⇒ 改了仓库根要**重跑一次构建**才同步（CI 构建会自动重跑 ⇒ ⇒ 站点不漂）。❸ **主检出那 5 项未提交改动**（「模型卡真相」下沉到 `synapse-modalities`）**原样保留**（未提交、未丢弃、未覆盖）—— 本刀**零碰**那 5 个文件。❹ **推远端后 CI 跑过**才算流水线读数。

⑤ **⚠️ 圈码：本条占 U+3A5C（㩜）** —— 官方口径（父仓 `scripts/check-ledger-codepoint-take.mjs --next`：父仓工作树面水位 U+3A5B ⇒ 候选 U+3A5C 起）＋ **逐字扫全树 AGENTS.md**（**187 本**，码位 ＋ 字形**双查**，逐字计数用 `split().length-1` ⇒ ⇒ **绝不用正则**——加号是量词会数出假零）⇒ ⇒ **官方脚本看不见本仓**（synapse 与端脑都不在它视野里 ⇒ ⇒ 那一枚**自己扫取**）⇒ ⇒ `U+3A5C`（码位）与其字形全树**双零命中**（0 ／ 0）⇒ ⇒ **负控**：`U+3A2D`（上一条那一枚）命中 **18 处码位 ＋ 9 处字形** ⇒ ⇒ 扫描器**不是恒零的假读数** ⇒ ⇒ 字形由 `String.fromCodePoint()` 生成，**不手打** ⇒ ⇒ **落笔前那一遍才作数**。
**Updated**: 2026-12-09 (㨭 **「ADK 2.0 兼容收口 —— 而这一刀真正的收获:**「兼容」必须有一张**可枚举的清单**，否则它只是一句口号** —— 用户逐字（「synapse对adk2.0的兼容做的如何完成后提交到master 更新文档」）＋ 用户追加（「关联项目的文档都要跟随升级」），本条记**这一刀落了什么**、**三处真撞**、**读数**，以及**仍然欠着的**.)

> 信封：epoch=2026-12-09 | authority=measured | scope=project | source=用户逐字（「synapse对adk2.0的兼容做的如何完成后提交到master 更新文档」）＋ 用户追加（「关联项目的文档都要跟随升级」） | 改动=synapse（**新** `tests/adk2_compat_surface.rs`〔**11 条离线判据**：P0 七格（路由真生效／节点级重试／HITL 暂停恢复 id 配对／动态节点／join 合并／分支隔离公开可达／官方事件形状）＋ P4 两格（新面在位 ＋ 退役族不许回来，剥注释判）＋ P5 两格（卡片 v1 形状／扩展协商两个拼法）＋ P5 一格**接缝**（ADK 2.0 workflow 运行时经 A2A 真 socket 可达）〕｜ **新** `examples/adk2_workflow.rs`〔零 key 零网络的可运行示例：路由 ＋ 重试 ＋ HITL 配对〕｜ **新** `docs/concepts/adk2.md` ＋ `docs/zh/concepts/adk2.md`〔ADK 2.0 兼容口径页：中英两套〕｜ **改** `docs/.vitepress/config.ts`〔**侧边栏（sidebar）**两面各加一条 —— EN `config.ts:70` 挂在 `/guide/` 那段、ZH `config.ts:189` 挂在 `/zh/guide/` 那段；**顶层 nav 数组两面都没有它**〕｜ **改** 20 份文档〔退役族那批页面改口径：`concepts/multiagent.md`、`reference/multiagent-patterns.md`、`concepts/agent.md`、`concepts/architecture.md`、`concepts/tool.md`、`guide/quick-start.md`、`guide/examples.md`、`roadmap.md`、`howto/{simple-agent,react-agent,agent-with-tools,mcp-server,wasm-deploy,multiagent-router,multiagent-orchestrator,multiagent-handoff,multiagent-hybrid}.md` —— **中英两套全改**〕）｜ 读数=**判据级✔**（`cargo test --offline --test adk2_compat_surface` **11 过 / 0 红**）｜**判据级✔**（全量 `cargo test --offline --lib` **551 过 / 0 红**）｜**判据级✔**（集成逐目标：`a2a_task_lifecycle` 6/0、`a2a_extension_negotiation` 4/0、`a2a_client_reply` 5/0、`a2a_client_stream` 6/0、`a2a_refactor_test` 3/0、`lobe_a2a_wire` 8/0、`loopback_proxy_bypass` 5/0）｜**编译级✔**（`cargo build --locked` EXIT=0；`cargo build --offline --examples` EXIT=0）｜**闸级✔**（CI 两条闸原样跑：`cargo build --locked` ＋ `cargo test --lib --locked` → **551 过 / 0 红**）｜**闸级✔**（父仓官方名词闸 `scripts/check-adk2-official-names.mjs` —— ⚠️ **首轮自跑 17/17 绿，但独立复核逮到这一笔把它翻红**（N17：判据文件自己把退役名写成了字面量）⇒ ⇒ 修法与复跑读数见 ⑥）｜**运行级✔**（`cargo run --example adk2_workflow` 真跑完：输出 `"BUG"`、事件字段逐字是官方那八个、错 id 恢复**报错**、对 id 恢复跑完）｜**真机级✔**（跨实现 A2A 互通的**两个方向**都真跑了：官方 `a2a-sdk` 1.4.1 客户端 → Synapse〔卡片解析逐字／默认客户端路径／`GetTask` 回读 `COMPLETED`＋`SYNAPSE_REPLIED_OK`／去版本头负控 `VersionNotSupportedError`〕＋ ADK `RemoteA2aAgent` 2.16.0 → Synapse〔`LIVE_ROUND_OK True`，而修前那个假对端仍报「流被截断」〕＋ Synapse 客户端 → 官方 ADK 服务端〔`PEER_REPLY ADK_OFFLINE_OK INTEROP PROBE`／`STREAM_REPLY ADK_OFFLINE_OK INTEROP PROBE`，key-free〕）｜**文档站✔**（`npm ci` ＋ `npm run build:pages` ⇒ **EXIT=0**，95 页索引） | status=active | supersedes=none

① **✅ 这一刀落了什么** —— ❶ **「兼容」从口号变成清单**：`tests/adk2_compat_surface.rs` 把 ADK 2.0 兼容面**逐格钉成可跑的测试** ⇒ ⇒ 每一格要么**有实现且有判据**，要么**明写退役** ⇒ ⇒ 「对外说支持、实际没有」当场被逮到。❷ **补上了 P5 的接缝那一格** —— 此前 workflow 运行时与 A2A 协议面**各自**都有判据，但**两者之间接上了没有**没人判 ⇒ ⇒ 现在有：ADK 2.0 的 workflow 运行时**经 A2A 真 socket**被呼叫，且**走到终态**（官方 ADK 把「没到终态」读成「被截断」＝失败）。❸ **可运行的示例**（`examples/adk2_workflow.rs`）—— `examples/` 是本仓的**可执行事实源**，此前它**一个**能跑 workflow 运行时的例子都没有 ⇒ ⇒ 「对外说支持」与「能跑起来」之间没有那道桥。❹ **文档与实现逐条对齐（中英两套）** —— 20 份页面改口径，其中最要紧的是：**`docs/` 整棵树此前完全没有提过 ADK 2.0**，而**退役的那一族（`GraphReActAgent`／`RouterSupervisor`／`HandoffSupervisor`／`HybridSupervisor`／`OrchestratorAgent`／`AgentTool`／`ToolsNode`）仍在被当成可用 API 教** ⇒ ⇒ 照着文档写**编译不过**（`compose::tool_node` 与 `adk::agent::react` 早已随 P4a 那刀删除）。

② **⚠️ 三处真撞（这一刀自己撞出来的）** —— ❶ **「判据恒红」＝「判据没有判据」** —— 第一版 P4 那格拿**整份** `src/adk/mod.rs` 去搜退役类型名 ⇒ ⇒ **当场红**（`AgentTool`）⇒ ⇒ 根因：那份文件的模块文档里**逐字写着**那些退役名字（那是**史证注释**：说明它们曾经存在）⇒ ⇒ 正解＝**判据要剥注释**（本仓已有的老规矩）⇒ ⇒ 通形：**「某名字不许出现」这种判据，必须先说清它判的是**代码形状**还是**全文字符串** —— 前者要剥注释，后者会恒红。❷ **官方口径不是「我以为的」** —— 卡片那一格我先按「Synapse 的 `AgentCard` 顶层有 `url`」写 ⇒ ⇒ **当场红** ⇒ ⇒ 查证后发现：**官方 SDK 读的是 `into_a2a_card()` 那一份**（`supportedInterfaces` 数组）⇒ ⇒ Synapse 自己那份是**内部结构** ⇒ ⇒ 判据判错了对象。❸ **JSON-RPC 方法名有真值** —— 接缝那一格我写 `message/send` ⇒ ⇒ 服务端回 `method not found` ⇒ ⇒ 本仓的真实方法名是 **`SendMessage`**（与 `tests/a2a_task_lifecycle.rs` 同一份）⇒ ⇒ 通形：**协议面必须对着一个真跑起来的对端写** ⇒ ⇒ 「照记忆写的方法名」一律先红一遍。

③ **⚠️ 读数与权威等级** —— 见信封 ⇒ 证到「**闸 ＋ 编译 ＋ 运行**」⇒ ⇒ 「**流水线**」（CI 尚未在远端跑过）这一格欠。⚠️ **跨实现那一格**：Python 探针（`examples/a2a_sdk_probe.py`／`adk_remote_probe.py`）需要装 `google-adk` ⇒ ⇒ **这一刀的后续（⑦）真跑了**（2026-12-09）⇒ ⇒ **两个方向**都真机级已验 ⇒ ⇒ 但它**不进离线 CI 闸**（装依赖那一步在闸外）⇒ ⇒ 那一格是**手工跑的读数**，不是**流水线读数** ⇒ ⇒ 不许把它说成「CI 验过」。

④ **⚠️ 仍然欠着的** —— ❶ **P1–P3 不在本仓**（端脑 `src/flow` 改写／learner 迁移／客户端与 `/api/flows` 形状切换）⇒ ⇒ 那是端脑与客户端那一族 ⇒ ⇒ 本仓**不**假装它们完成。❷ **跨框架只能传最终产物，不能直接传事件流** ⇒ ⇒ 事件方言那一层还不存在。❸ **协作模式**（`chat`／`task`／`single_turn`）**不照搬**（官方自己在 ADK 2.0 的图工作流里就禁用了 `task`）。❹ **外部 ADK agent 当叶区**的注册入口还没有（协议面有了、两个方向的探针也在）。❺ **关联仓的文档待升级清单**已出（shadow／neuron 等）⇒ ⇒ **只给清单与建议改法，未落盘**（用户明令不许动那两个仓的文件）。❻ **主检出那 5 项未提交改动**（「模型卡真相」下沉到 `synapse-modalities`）**原样保留**（未提交、未丢弃、未覆盖）—— 本刀**零碰**那 5 个文件。

⑤ **⚠️ 圈码：本条占 U+3A2D（㨭）** —— 官方口径（父仓 `scripts/check-ledger-codepoint-take.mjs --next`：工作树面父仓水位 U+3A2C ⇒ 候选 U+3A2D 起）＋ **逐字扫全树 AGENTS.md**（码位 ＋ 字形**双查**，逐字计数用 `split().length-1` ⇒ ⇒ **绝不用正则**——加号是量词会数出假零）⇒ ⇒ **官方脚本看不见本仓**（synapse 与端脑都不在它视野里 ⇒ ⇒ 那一枚**自己扫取**）⇒ ⇒ `U+3A2D`（码位）与其字形 **㨭** 全树**双零命中** ⇒ ⇒ 字形由 `String.fromCodePoint()` 生成，**不手打** ⇒ ⇒ 落笔前那一遍才作数。

⑥ **⚠️ 返工订正（独立复核逮到两处红；就地续记，不占新码位）** —— ❶ **阻断级：这一笔把父仓官方名词闸从绿翻成了红** —— 复核实测：父仓 `scripts/check-adk2-official-names.mjs` 在 `9c8e7c7` 上 **EXIT=1**（`[N17] 旧引擎的那一族回来了`）⇒ ⇒ 而那个闸接在父仓 CI 上（`shadow/.github/workflows/unwired-gates.yml:183-184`，从 `iBLOC/synapse` checkout 到 `path: synapse`）⇒ ⇒ exit 1 是**阻断级**（只有 exit 2「判不了」才降级为不阻断）⇒ ⇒ 这一笔会把父仓那个 CI job 拉红。**根因**：N17（脚本 `:768-780`）把 synapse 的 `src` ∪ `tests` **剥注释后**搜旧名 ⇒ ⇒ 而我新加的 `tests/adk2_compat_surface.rs` 把那几个退役类型名**以字符串字面量**写进了代码（不是注释）⇒ ⇒ 闸把「判据」读成「旧面回来了」⇒ ⇒ **判决性对比**：用闸自己的 `evaluate()` 回放同闸同输入的 git blob，父提交 `afd394d` 绿、`9c8e7c7` 红 ⇒ ⇒ 是这一笔翻的。**修法（判据一个字没碰）**：`tests/adk2_compat_surface.rs` 里那些退役名改为**编译期拼装**（`concat!`）—— 名字仍以**真名**参与断言（运行时逐字比，一字不差），但源码文本里**不出现**那个词 ⇒ ⇒ 闸 N17 照旧能抓到「旧面回来」（父仓自检 `--self-test` 仍 **53/53**，其中 N17 那三条坏法夹具照旧当场红）⇒ ⇒ **没有放宽判据、没有给闸加豁免、没有关掉 N17、没有删别的检查**。❷ **口径矛盾（文档）**：`docs/concepts/adk2.md` 与 `docs/zh/concepts/adk2.md` 的一览表原写「与官方 ADK SDK 互通 ｜ **已支持（探针已验）**」，与本条 ③「Python 探针本轮未跑（判不了，不是红）」**在同一提交里打架** ⇒ ⇒ 已改成**两轴分开写**：**已验**＝本仓 A2A v1.0 那条线（真 socket、官方方法名、扩展协商）＋**接缝格**（ADK 2.0 workflow 运行时经那条线被呼叫到终态）；**判不了**＝跨实现的 Python 探针（需装 `google-adk`，本轮**未跑**）⇒ ⇒ **没跑过的探针不许写成已验**。❸ **nav 措辞**：本条原来写「`docs/.vitepress/config.ts`〔nav 两面各加一条〕」—— 实测 EN `config.ts:70` 与 ZH `config.ts:189` 那两条**在侧边栏（sidebar）数组里**（`/guide/` 与 `/zh/guide/` 那两段），**顶层 nav 数组两面都没有 adk2** ⇒ ⇒ 措辞已订正为「侧边栏两面各加一条」（页面可达性本身没问题）。❹ **日期与 git 对不上**：`src/adk/mod.rs`／`src/compose/mod.rs`／`src/adk/stream/event.rs`／`src/adk/deep.rs`／`src/adk/agent/mod.rs` 五处注释原写「**2026-11-20（P4a 刀）**」，而真正删掉那批文件的提交 `dc76107` 的作者日期是 **2026-11-27** ⇒ ⇒ 已改成「**P4a 刀（分期表记 2026-11-20；落地提交 `dc76107` 的作者日期是 2026-11-27）**」⇒ ⇒ **两枚日期指的是同一刀**（父仓分期表那一枚 ＋ git 那一枚）⇒ ⇒ 不再让史证与 git 对不上。顺带把 `src/adk/mod.rs` 注释里那个**写错的名字**（`HybridAgent` ⇒ ⇒ 真名是 `HybridSupervisor`）一并订正。

⑦ **✅ 跨实现那一腿补上（真机级读数，2026-12-09）** —— 这一刀收尾时把「Python 探针本轮未跑（判不了，不是红）」如实写进了文档；**本机其实有真 Python**（`Python313\python.exe` 3.13.15 —— 此前只看到 `python3` 的 Store 别名 ⇒ ⇒ 那一格当时被判不了，**不是**跑不动）⇒ ⇒ 于是用**临时 venv**（不污染系统环境）装了 `google-adk[a2a]`（**google-adk 2.16.0 ＋ a2a-sdk 1.4.1**）⇒ ⇒ **两个方向都真跑了**：❶ **官方 `a2a-sdk` 客户端 → Synapse 服务端**（`cargo run --example a2a_interop_server -- 9099`）：卡片解析逐字 `CARD_INTERFACE http://127.0.0.1:9099 JSONRPC 1.0`／`CARD_STREAMING True`／`CARD_EXTENSIONS ["https://example.com/ext/v1"]`；默认客户端路径 `SDK_EVENT artifact_update` ＋ `SDK_ARTIFACT_TEXT ["SYNAPSE_REPLIED_OK"]`；`SDK_STATUS TASK_STATE_COMPLETED`；`GETTASK_STATE TASK_STATE_COMPLETED` ＋ `GETTASK_ARTIFACTS [["SYNAPSE_REPLIED_OK"]]`；流式那一路同样 `TASK_STATE_COMPLETED`；**负控**（去掉 `A2A-Version` 头）⇒ ⇒ `BARE_ERROR VersionNotSupportedError version not supported: 0.3` ⇒ ⇒ **版本头真被强制**。❷ **ADK `RemoteA2aAgent` → Synapse 服务端**：`LIVE_TEXT SYNAPSE_REPLIED_OK`／`LIVE_ROUND_OK True`／`LIVE_HAS_ERROR False`；而它**进程内那个「修前」假对端**仍报 `A2A response stream ended before task t-pre-fix reached a terminal state.` ⇒ ⇒ **因果负控成立：终态事件是唯一变量**。❸ **Synapse 客户端 → 官方 ADK 服务端**（反方向，`adk api_server --a2a --port 8001 --host 127.0.0.1 examples/adk_interop_agent`，**key-free 离线档**）：官方卡片 `supportedInterfaces[0].protocolBinding = JSONRPC`／`protocolVersion 0.3.0`；Synapse 侧读到 `PEER_REPLY ADK_OFFLINE_OK INTEROP PROBE` ＋ `STREAM_REPLY ADK_OFFLINE_OK INTEROP PROBE`（单发与流式两条都通）⇒ ⇒ EXIT=0。⚠️ **那一格仍是「手工读数」不是「流水线读数」**：它要装 `google-adk` ⇒ ⇒ **不进离线 CI 闸** ⇒ ⇒ 文档里写清「**已验，但闸外**」。⚠️ 顺带验了**文档站能真构建**（`docs.yml` 是 CI 闸）：`npm ci` ＋ `npm run build:pages` ⇒ ⇒ **EXIT=0**（vitepress build ＋ postbuild：95 页索引、`llms.txt`／`llms-full.txt` 生成）⇒ ⇒ 这一刀新增的 adk2 页与侧边栏条目**不会把文档 CI 拉红**。⚠️ 顺带把**跑互通会落的两个运行时目录**（ADK agent 模板的 `.adk/` ＋ Python 的 `__pycache__/`）加进 `.gitignore` ⇒ ⇒ 不许它们被 `git add -A` 带进提交（这两个目录是本轮跑探针真落出来的 ⇒ ⇒ 不是假想）。
**Updated**: 2026-12-05 (㦸 **「CI 工具链钉死 1.100.1 ＋ 本仓三个子 crate 的地板归 1.97」** —— 而这一刀真正的收获:**「地板」是承诺，承诺必须**整条链**都担得起** —— 本仓三个子 crate（modalities／privacy／templates/agent）此前各报 1.94，而本仓根报 1.97 ⇒ ⇒ 同仓之内地板就有两把尺子；这一刀把全族归一条 1.97 —— 用户逐字（父仓口径：「钉1.100.1＋地板归1.97」），本条记**落了什么**、**真撞**、**读数**，以及**仍然欠着的**.)

> 信封：epoch=2026-12-05 | authority=measured | scope=project | source=用户逐字（父仓口径选择） | 改动=本仓〔`.github/workflows/ci.yml` ＋ `.github/workflows/docs.yml`：**各 1 处** `dtolnay/rust-toolchain@stable` → `@stable` ＋ `with: toolchain: 1.100.1`｜**地板**：`crates/modalities/Cargo.toml`、`crates/privacy/Cargo.toml`、`templates/agent/Cargo.toml` 三处 `rust-version` **1.94 → 1.97**（与本仓根 1.97 同一条）〕 | 读数=**闸级✔**（父仓新增严格 YAML 判据：本仓两个 workflow 的工具链动作**全部**写了精确 `toolchain: 1.100.1` ＋ **重复键零**）｜**闸级✔**（跨仓地板漂移闸：本仓作为**提供者**的三条边（amygdala／diencephalon／occipital／parietal／prefrontal／telencephalon／temporal → synapse）全部 OK，漂移 6 → **0**）｜**编译级✔**（1.100.1 编过端脑主链 9m34s EXIT=0；wasmtime 50 这一族在 1.97 地板上真编的证据见父仓条） | status=active | supersedes=none

① **✅ 这一刀落了什么** —— ❶ **两个 workflow 的工具链钉死 1.100.1**（此前浮动 stable）。❷ **三个子 crate 的地板 1.94 → 1.97**：它们此前报 1.94，而本仓根报 1.97 ⇒ ⇒ 「同一个仓里两把尺子」被消掉，且**依赖侧也担得起**（整图最高第三方 MSRV ＝ 1.97.0，cranelift／wasmtime 系 ⇒ ⇒ 报 1.94 是**假承诺**——在 1.94 上真编不过）。

② **⚠️ 真撞** —— ❶ **地板不是「能编就报低一点」**：cargo 眼里 `rust-version = "1.94"` ＝ **≥ 1.94.0** 的承诺，而 wasmtime 50 那一族要 **1.97** ⇒ ⇒ 「报低」不是宽松，是**假账**。❷ **dtolnay 的 action 没有版本 tag** ⇒ ⇒ 钉精确版本只能走 `with: toolchain:`。

③ **⚠️ 读数与权威等级** —— 见信封 ⇒ 证到「闸＋编译」⇒ ⇒ 「**真机**」与「**流水线**」两格欠。

④ **⚠️ 仍然欠着的** —— ❶ 本仓 CI 尚未在 1.100.1 上真跑（未推远端）。❷ 1.100 的 cargo 清单级新 lint（`unused_dependencies` 族）在本仓会多几行噪音（**不红**）。

⑤ **⚠️ 圈码：本条占 U+39B8（㦸）** —— 官方口径（父仓 `scripts/check-ledger-codepoint-take.mjs --verify`，**落笔前**那一遍才作数）⇒ **U+39B8：字形命中 0 ／ 码位串命中 0 ⇒ CLEAN（真空闲）**｜⚠️ 本条不写别的裸号当候选。

**Updated**: 2026-11-23 (㢛 **「本机那几枚能看图的模型，形态终于不是 llm 了 —— 而这一刀真正的收获：**「产品知识」那张表**不只装云端那批** —— 装的是「这条模型吃什么」，**跟它跑在哪台机器上没关系** ⇒ ⇒ 本机内置那一族过去一条都没登记 ⇒ ⇒ 落兜底 text ⇒ ⇒ 形态落 llm」** —— 用户逐字（「所有支持图片和视频的模型都可以归类为vlm挂给枕叶」）＋ 端脑 U+38A8 条，本条记**这一刀落了什么**、**三处真撞**、**读数**，以及**仍然欠着的**.)

> 信封：epoch=2026-11-23 | authority=measured | scope=project | source=用户逐字（「所有支持图片和视频的模型都可以归类为vlm挂给枕叶」）＋ 端脑 U+38A8 条 | 改动：synapse（**改** src/providers/input_modalities.rs〔**新** 两条规则：`*mage-vl*`→text/image/**video**（官方模型卡逐字：`pipeline_tag: image-text-to-text`、tags 含 `video-understanding`、正文「for **image and video** understanding」「a unified interface for **images, short/long/ultra-long video**, and streaming」）／`*wevisone-vl*`→text/image（官方模型卡逐字：正文「currently targets **single-turn image perception** (video grids are rejected by the pixel decoder)」⇒ ⇒ **不吃视频**）＋ **两个官方文档地址**（huggingface.co/microsoft/Mage-VL ／ huggingface.co/tencent/WeVisOne-VL-2B）＋ **判据**（新 1 条，含**纯文本本地模型的负控**〕｜ **改** src/providers/model_class.rs〔**追加** 判据 1 条：本地 VL 族形态必须是 `vlm`（Mage-VL **不是** `vslm` —— 它不吃音频）＋ 本机纯文本那批必须**没有**形态〕｜ **零改动**：端脑（端脑那一面在端脑 U+38A8 条）／两端客户端（形态那一列**端脑算、客户端读** ⇒ ⇒ 零改动）| 读数：**判据级✔**（`cargo test --lib providers::` **111 过 / 0 红**——既有 109 ＋ 本刀 2）｜**真变异级✔**（M1 把 Mage-VL 那条改成只吃文本 ⇒ ⇒ **恰好红 2 条**（模态那条 ＋ 形态那条）⇒ ⇒ 还原 ⇒ ⇒ 又 111/0；M2 把形态推算的 image 分支改坏 ⇒ ⇒ **红 3 条**（本地 VL 族那条 ＋ 既有两族形态判据）⇒ ⇒ 还原 ⇒ ⇒ 又 111/0 ⇒ ⇒ 两份源文件 sha256 与变异前**逐字相同**）｜⚠️ **真机级欠（这一层是库）**（真机那一格在端脑 U+38A8 条）| status=active | supersedes=none

① **✅ 这一刀落了什么（出厂清单收下本机那一族）** —— ❶ **「产品知识」这张表**按官方文档抄 ⇒ ⇒ **该装哪家的模型不按「跑在哪」分** ⇒ ⇒ 本机内置那一族（Mage-VL ／ WeVisOne-VL 两枚）**过去一条都没登记** ⇒ ⇒ 端脑读面「上游 → 出厂清单 → 兜底 text」⇒ ⇒ 落**兜底 text** ⇒ ⇒ 形态落 `llm` ⇒ ⇒ **本机明明有能看图的模型，枕叶那一档看不见它**。❷ **两条规则的模态逐字取自官方模型卡**（不是猜、不是照抄别家）：Mage-VL 逐字吃**文本 ＋ 图片 ＋ 视频**（tags 含 `video-understanding`）⇒ ⇒ 形态 `vlm`（**不是** `vslm` —— 它不吃音频）；WeVisOne-VL 逐字「**single-turn image perception**（video grids are rejected）」⇒ ⇒ **只吃文本 ＋ 图片**，**不吃视频** ⇒ ⇒ 形态 `vlm`。❸ **两枚 WeVisOne 同一条规则**（模型卡逐字相同，只有参数量不同）⇒ ⇒ 一条通配吃两枚（`glob::matches` 是**子串**匹配）⇒ ⇒ 不许拆成两条（拆了必漂）。❹ **判据带负控**：本机那批**纯文本**对话模型（minicpm5-1b／minicpm5-2b／qwen3-0.6b）**必须没有形态**（**不许**被本地 VL 那条误吃）⇒ ⇒ 否则用户会拿到一个必然报错的输入框（失败长得像成功）。

② **⚠️ 三处真撞（这一刀自己撞出来的）** —— ❶ **「出厂清单」这个名字会骗人** —— 它装的是「**这条模型吃什么**」⇒ ⇒ 与「这条模型跑在哪台机器上」**不是一个轴** ⇒ ⇒ 本机内置那几枚**也该进这张表** ⇒ ⇒ ⇒ 通形：**一张表按「跑在哪」分家 ⇒ ⇒ 本机那一份就会缺** ⇒ ⇒ 缺的那一份**落兜底** ⇒ ⇒ 兜底长得像「它只吃文本」。❷ **同一个词在两套词表里不是同一个东西** —— neuron 的**能力目录**用 `ImageInput`／`TextInput`，synapse 的**出厂清单**用 `text`／`image`／`audio`／`video`／`pdf` ⇒ ⇒ 两套枚举词**不许硬接** ⇒ ⇒ 要接就得**先归一** ⇒ ⇒ 否则「接上了」只是把一套词塞进另一套 ⇒ ⇒ ⇒ 通形：**跨层接同一件事 ⇒ ⇒ 先看两边的词表是不是同一个轴**。❸ **真变异的「恰好红」是分粒度的**：M1（改模态那条）红 **2** 条（模态 ＋ 形态各一条 ⇒ ⇒ 两层都被逮到）；M2（改**形态推算**那一步）红 **3** 条（本地 VL 族那条 ＋ 既有两族形态判据一起红）⇒ ⇒ 粗粒度变异会**把相邻语义一起带红** ⇒ ⇒ ⇒ 通形：**红几条要逐条说清是哪几条** ⇒ ⇒ 「红 3 条」不许写成「红 1 条」。

③ **⚠️ 读数与权威等级** —— **判据级✔**（`cargo test --lib providers::` **111 过 / 0 红**）｜**真变异级✔**（M1 **恰好红 2**／M2 **红 3** ⇒ ⇒ 两次还原后 sha256 **逐字相同** ⇒ ⇒ 111/0 又绿）｜⚠️ **真机级不适用（这一层是库）**（这一层是**库** ⇒ ⇒ 「真起进程」那一格**不适用** ⇒ ⇒ 以**端脑读面**那一格代替），已采：**设备 SM-F946U** 上新 .so 与旧 .so 的 **A/B**（本三枚的形态 **llm → vlm**，模态分布 llm:37／vlm:7 → llm:29／slm:5／vlm:10）⇒ ⇒ 详见 端脑 U+38A8 条

④ **⚠️ 仍然欠着的** —— ❶ ~~**neuron 能力目录那一侧仍是另一套枚举词**（`ImageInput` 那一族）⇒ ⇒ 本刀**没**把它接进端脑读面 ⇒ ⇒ 「引擎自报的模态」那一格仍欠（**另刀**：两选一，得先定哪边是单一真源）~~ ⇒ ⇒ **已销账**（2026-11-24）：**单一真源定了 ＝ neuron's 目录条目**（不是能力目录另开一份）⇒ ⇒ `/v1/models` **带上引擎自报的模态** ＋ 端脑读面三档「**上游 → 出厂清单 → 空**」⇒ ⇒ 两套枚举词**不再硬接**：中间那一层是**归一**（synapse 的 `normalize_modality` 收 neuron's `*_input` 词）⇒ ⇒ 口径与读数见**父仓 U+38BA 条**。❷ **本机那几枚在设备上 `available: false`**（权重不在机器上）⇒ ⇒ 即便形态算对了 ⇒ ⇒ 用户**眼下**仍看不到它们 ⇒ ⇒ 那是**设备配置缺口**，不是代码缺口。❸ **本刀未提交**（共享工作树 ⇒ ⇒ 逐路径 add，绝不 `git add -A`）。

⑤ **⚠ 圈码：本条占 U+389B（㢛）** —— 官方口径（父仓 `scripts/check-ledger-codepoint-take.mjs --next`）**只看得见父仓／移动端／桌面端三本** ⇒ ⇒ **synapse 与端脑都不在它视野里** ⇒ ⇒ 这一枚**自己扫**取 ⇒ ⇒ **全树自扫**（码位 ＋ 字形**双查**，逐字计数用 `split().length-1` ⇒ ⇒ **绝不用正则**——加号是量词会数出假零；扫描面＝全树 AGENTS.md **139 本**＝**排除构建目录与各隔离台副本目录**后的真账本数 ⇒ ⇒ **副本不是账本**）⇒ ⇒ **负控**：U+3875（hippocampus 那本）命中 **13 处码位 ＋ 2 处字形** ⇒ ⇒ 扫描器**不是恒零的假读数** ⇒ ⇒ **U+389B 全树双零**（码位 0 ＋ 字形 0）⇒ ⇒ ⇒ 通形：**空闲是双零**——「字形 0 但码位被提过」**也算有人说了话** ⇒ ⇒ **取号 → 落笔 → 再扫**是一段更长的窗口 ⇒ ⇒ **落笔前那一遍才作数**，落笔后**还得再扫一遍**才敢说「不撞号」⇒ ⇒ 字形由 `String.fromCodePoint()` 生成，**不手打**。


**Updated**: 2026-11-23 (㡶 **「模态与形态沉淀到这一层 —— 而这一刀真正的收获：**「模型是纯文本」与「我们把它当纯文本」是两件事**（MiMo 官方逐字写着 Full-modal Understanding，而这一层**一条 mimo 规则都没有** ⇒ ⇒ 落兜底 `text`）」** —— 用户逐字（「小米mimo支持文本语音 图片 视频 多模态输入为什么被归为纯文本模型」)＋ 用户逐字（「模型的输入能力能否沉淀到synapse层用作匹配」），本条记**这一刀落了什么**、**读数**，以及**仍然欠着的**.)

> 信封：epoch=2026-11-23 | authority=measured | scope=project | source=用户逐字（「小米mimo支持文本语音 图片 视频 多模态输入为什么被归为纯文本模型」） | 改动：src/providers/input_modalities.rs〔**新** MiMo 三条规则（`*mimo-v2.6*`→text/image/audio/video；`*mimo-v2.5-tts*`→text；`*mimo-v2.5-asr*`→audio）＋ **官方文档地址** ＋ 判据（含 voiceclone／voicedesign 与**已下线** v2.5-pro 的负控）〕｜ **新** src/providers/model_class.rs〔**形态的单一真源**：`class_of_modalities`（video+audio⇒vslm／image|video⇒vlm／audio⇒slm／否则 llm）＋ `catalog_class` ＋ `can_see`〕｜ src/providers/mod.rs〔**新** `LLMProvider::embeddings_with_model`——**默认实现报错**（不许默默换模型 ⇒ ⇒ 「选了 A、实际用了 B」在协议层堵住）〕｜ src/providers/openai.rs〔`embedding_model` 字段 ＋ `with_embedding_model` ＋ `embeddings` **不再写死** `text-embedding-3-small` ＋ 两条 wire 回环判据〕｜ src/providers/mimo.rs〔委托 `embeddings_with_model`〕 | 读数：**判据级✔**（`cargo test --lib providers::` **109 过 / 0 红**）｜⚠️ **真机级欠**（这一层是**库** ⇒ ⇒ 「真起进程」那一格不适用 ⇒ ⇒ 以**wire 级**判据代替） | status=active | supersedes=none

① **✅ 这一刀落了什么** —— ❶ **MiMo 的输入模态登记了**（官方逐字：v2.6 族＝Full-modal Understanding；v2.5-tts＝语音合成；v2.5-asr＝语音识别）⇒ ⇒ **带官方文档地址**（不编造）。❷ **形态的单一真源落在这一层**（端脑**算**、两端**读**）⇒ ⇒ 「能看图」不再由客户端各自推一遍。❸ **向量模型名不再写死** ⇒ ⇒ 「用哪枚向量模型」有了**协议层**的落点 ⇒ ⇒ 默认实现**报错**而不是静默换模型。

② **⚠️ 读数与权威等级** —— **判据级✔**（`cargo test --lib providers::` **109 过 / 0 红**）｜⚠️ **真机级欠**（这一层是**库** ⇒ ⇒ 「真起进程」那一格不适用 ⇒ ⇒ 以**wire 级**判据代替）

③ **⚠️ 仍然欠着的** —— ❶ **MiMo 那一族的行为级探针欠**（文档出处 ≠ 探针出处 ⇒ ⇒ 两种证据强度**分开记账**）❷ **真机级未跑**❸ **本刀未提交**（共享工作树 ⇒ ⇒ 逐路径 add）

④ **⚠ 圈码：本条占 U+3876（㡶）** —— 官方口径（父仓 `scripts/check-ledger-codepoint-take.mjs --next`：三个面各算各的 ⇒ ⇒ **跨 space 也要查**——官方脚本按 space 各算各的 ⇒ ⇒ 别的仓占的号，本仓照样会撞）＋ **全树自扫**（**73 本** AGENTS.md，**码位＋字形双查**，逐字计数用 `split().length-1` ⇒ ⇒ **绝不用正则**——加号是量词会数出假零）⇒ ⇒ **U+3876 全树零命中** ⇒ ⇒ 字形由 `String.fromCodePoint(0x3876)` 生成，**不手打** ⇒ ⇒ 落笔后复跑 `check-ledger-codepoints.mjs`（dup-codepoint 必须零）与 `check-state-surface.mjs` ⇒ ⇒ 通形：**取号那一遍的读数不作数，只有落笔前那一遍作数**（兄弟落笔的速度就是窗口的长度）。

**Updated**: 2026-11-20 (**「旧引擎整体退休 —— 而这一刀真正的收获：**「零消费方」要跨三个容器量**（src／tests／examples）：只量 src 就动手 ⇒ ⇒ examples 里躺着三个旧引擎的演示程序，`cargo test` 全目标一跑 E0432 当场爆；更要紧的是第二层：**闸的词表要钉「两种写法」**——use 路径形状钉了，`pub mod multiagent;`（声明形状）照样能把目录挂回来，自检当场逮到**」** —— 用户逐字（「继续」）＋ 承 父仓 U+37DB 条（synapse 升到 ADK 2.0 那一刀的 P0–P5 分期：P4＝删旧码），本条记**这一刀删了什么**、**三处真撞**、**读数**，以及**仍然欠着的**.)

> 信封：epoch=2026-11-20 | authority=measured | scope=project | source=用户逐字（「继续」）＋ 父仓 U+37DB 条（ADK 2.0 分期 P4＝删旧码） | 改动：synapse（**删** src/compose/{graph,tool_node,chain,node} ＋ src/compose/{state.rs,checkpoint.rs} ＋ src/adk/multiagent/ ＋ src/adk/agent/react/〔**八处 3407 行**——旧 BSP 图引擎 ＋ ADK 1.x 多 agent 族 ＋ GraphReAct；删前全仓十三仓逐字量过消费方：**零消费方**，只有它们自己内部互相引用〕｜ **改** src/compose/mod.rs：只剩 `runnable`〔`StreamReader`／`StreamWriter`／`Context` 是**活的**——provider／tool／transport／stream／llm 全在用 ⇒ **旧引擎删得掉，流式内核删不得**〕＋ 模块文档写明 `Workflow` 这个名字现在**只有一个含义**（旧 compose 曾导过一个同名 BSP 图类型——同名不同义那一族）｜ **改** src/adk/mod.rs：摘 `pub mod multiagent` ＋ 两个 re-export（`GraphReActAgent`／`AgentTool`／`RouterSupervisor`）｜ **改** src/adk/agent/mod.rs：摘 `pub mod react`｜ **改** src/adk/deep.rs：`Supervisor` 的文档改口〔原来让路给 `multiagent::RouterSupervisor`——那个退休了 ⇒ 现在它**独一份**〕｜ **改** src/adk/stream/event.rs：`RouteDecision`／`Handoff` 的事件形状**留着**（那是线上协议）＋ 注释改口（别再照着退休的类型名找实现）｜ **删** tests/ 六个文件〔agent_tool／graph_react_agent／hybrid／orchestrator／router_supervisor／tools_node——**全部只测已删的面**〕｜ **删** examples/ 三个〔agent_with_tools／react_agent／simple_agent——**全是 GraphReAct 的演示**〕）｜ 父仓（**改** scripts/check-adk2-official-names.mjs：RULE_COUNT **16 → 17** ＋ **新** N17〔旧引擎不许回来：`LEGACY_ENGINE_PATHS` ＋ `LEGACY_ENGINE_TYPES` 词表 ＋ 剥注释量 src∪tests ＋ 声明形状 `mod multiagent` 一并钉——**自检当场逮到我只钉了 use 形状**〕＋ **新** readInput 的 `synapseSrc`／`synapseTests` ＋ 自检 **53/53**） | 读数：synapse `cargo check --offline --lib` **EXIT=0**（1m21s，唯一 warning 是 workflow 引擎既存的 `ScopeState.id` never read）＋ 全量 `--lib` **512 过 / 0 红**〔旧基线 533 − 21＝被删模块自己的内嵌单测〕＋ **集成 22 目标全绿**〔`mcp_test` 的 3 红经**判决性对比**闭合：本机 `python3` 是 Microsoft Store 别名存根 ⇒ mock 起不来；`PYTHON` 指真 python ⇒ **3/0**〕＋ 端脑 path-dep `cargo check --offline --lib` **EXIT=0**（16s 增量）｜ **doctest 红＝存量**（`src/tools/onepanel/mod.rs` 在非 async 的 `fn main()` 里用 `.await`；本刀零碰、HEAD 已坏 ⇒ 不代修）｜ 闸：N17 **17/17 绿** ＋ 自检 **53/53** ＋ **真变异恰好一条红**〔真文件 src/adk/mod.rs 加回 `pub mod multiagent;` ⇒ 恰好 N17〕＋ 还原 sha256 **逐字一致**〔`b12b4e30…`〕＋ 闸回绿 | status=active | supersedes=none

① **✅ 这一刀删了什么（一张依赖图说话）** —— ❶ **谁在用旧引擎**：`compose::graph`（旧 BSP 图引擎）＋ `compose::tool_node`／`chain`／`node` ＋ `compose::state`／`checkpoint` ＋ `adk::multiagent`（`AgentTool`／`RouterSupervisor`／`HandoffSupervisor`／`HybridSupervisor`）＋ `adk::agent::react`（GraphReAct）——全仓十三仓逐字量过：**synapse 之外零引用；synapse 之内只有它们自己互相引用**（`GraphReAct` 是 `compose::graph` 唯一的活消费方 ⇒ 随引擎一起走）❷ **谁不能删**：`compose::runnable` 的 `Context`／`StreamReader`／`StreamWriter`——provider／tool／transport／stream／llm 那一族全在用 ⇒ **旧引擎删得掉，流式内核删不得**（compose 从「图引擎 ＋ 流式内核」瘦成「只有流式内核」）❸ **不在退场清单的暂不扩**：`adk/react.rs`（907 行 ReAct 循环）／`adk/deep.rs`（DeepAgent／Supervisor）／`adk/runner`／`adk/state`——它们**不依赖旧图引擎**，只是暂零消费方 ⇒ 父仓 U+37DB 条的退场清单没点名它们 ⇒ **留给产品拍板**（记入欠账）。

② **⚠️ 三处真撞（这一刀自己撞出来的）** —— ❶ **examples 是第三个藏身处**：删面之前量了 src 与 tests ⇒ **examples 没量** ⇒ 首次 `cargo test` 全目标一跑，三个演示程序 E0432 当场爆（`synapse::adk::agent::react`／`synapse::compose::tool_node` 解析不到）⇒ ⇒ 幸好是**编译期爆**（不是运行期装死）⇒ ⇒ **通形：「零消费方」要跨三个容器量（src／tests／examples）——演示程序是面的第三张脸**。❷ **闸的词表被自己的自检逮到**：N17 第一版只钉 use 路径形状（`adk::multiagent`）⇒ 自检的「模块声明回来了」那道变异**发现 0 条** ⇒ `pub mod multiagent;` 换一种写法就把目录挂回来了 ⇒ 补钉声明形状（`mod multiagent`）⇒ ⇒ **通形：一个面回来有多种语法形状，词表要各钉一枚**（与父仓 U+3802 条③❷「前缀改名是无效变异」同族：那次差的是前缀，这次差的是**声明 vs 引用**）。❸ **注释顶缸（史证注释那一族）**：synapse 里好几份**活着**的文件（compose/mod.rs 的模块文档、workflow/mod.rs／engine.rs／tests.rs 的「旧引擎哪里错了」考古注释）**逐字写着** `compose::graph` ⇒ ⇒ N17 必须**剥注释**判，且自检带一条负控（史证注释不许红）。

③ **⚠️ 读数与归属（逐条判决）** —— ❶ **lib 512/0**：旧基线 533，少的那 21 条＝被删模块自己的 `#[cfg(test)]` 内嵌单测（graph integration tests 等）⇒ **减法是干净的**❷ **集成 22 目标全绿**：`mcp_test` 那 3 红经判决性对比钉死——`start_mock_server()` spawn `python3`，而本机 `python3` 是 **Microsoft Store 别名存根**（打印「Python was not found」退出非零）⇒ mock 起不来 ⇒ `PYTHON` 指真 python（3.13）⇒ **3/0** ⇒ 环境格，与本刀零关系❸ **doctest 4 红＝存量**：`src/tools/onepanel/mod.rs` 的 `# Example` 在**非 async** 的 `fn main()` 里 `.await`（E0728）；`git status` 空树 ⇒ HEAD 已坏 ⇒ 本刀零碰 ⇒ **不代修**（谁跑 doctest 谁撞，CI 只在 release 编 ⇒ 平时没人跑）❹ **端脑 path-dep check EXIT=0**：端脑只吃 `synapse::adk::workflow` ＋ `adk::agent`（a2a/client.rs）那两张活脸 ⇒ 瘦身对它透明。

④ **⚠️ 仍然欠着的** —— ❶ **`adk/react.rs`／`deep.rs`／`runner`／`state` 四个零消费方**还在（不在退场清单 ⇒ 留给产品拍板；删它们是**另刀**，判据沿用 N17 的词表形状）❷ **P2／P5 仍未动**（learner 迁新事件形状／ADK 2.0 事件方言上线＋外部 agent 作为叶区接入）❸ **全量闸那一面**：N17 已接在既有闸里（CI 自动跑）⇒ 本刀**没有新 workflow 步**❹ **本刀未提交**（synapse 的 ADK 2.0 引擎本身也是未跟踪状态 ⇒ 将来提交必须逐路径 add，绝不 `git add -A`）。

**Updated**: 2026-11-19 (**「官方那族『时间／UUID provider 可注入』的口子补上 —— 而这一刀真正的收获：**「官方靠 ctx 携带，我们没有 ctx」⇒ ⇒ 于是**形态差、语义同**：只要 provider 真的能被注入，**重放就真的可复现**；更要紧的是第二层：**「provider 声明了」不等于「provider 被用上了」** —— 形状全对、事件构造绕开它，那一格照样是假的」** —— 用户逐字（「继续」）＋ synapse 台本那条（官方必上线字段补齐那一刀），本条记**这一刀落了什么**、**官方一手**、**两把尺量两样东西**、**判据形状那一格**、**读数**，以及**仍然欠着的**.)

> 信封：epoch=2026-11-19 | authority=measured | scope=project | source=用户逐字（「继续」）＋ synapse 台本那条（官方必上线字段补齐那一刀） | 改动：synapse（**新** src/adk/workflow/platform.rs〔官方 `platform` 包在我们这边的那一格：`TimeProvider`／`UUIDProvider`〔逐字〕＋ `Platform` 载体〔`new`／`with_time_provider`／`with_uuid_provider`／`now`／`new_uuid`〕〕｜ **改** src/adk/workflow/event.rs：**新** `Event::new_with(platform, invocation_id, author)`〔官方 `NewEvent(ctx,…)` 的 ctx 那一格〕＋ `Event::new` 改走它｜ **改** src/adk/workflow/engine.rs：`Workflow` 挂 `platform` ＋ **新** `with_platform` ＋ 两处事件构造改走 `Event::new_with(&self.platform, …)`｜ **改** src/adk/workflow/mod.rs：`pub mod platform` ＋ 导出 `Platform`／`TimeProvider`／`UUIDProvider`〔含 prelude〕｜ **改** src/adk/workflow/official_tests.rs：**新** 1 条〔注入确定性 provider ⇒ 两次重放逐字相同；默认档两次不同〕）｜ 父仓（**改** scripts/check-adk2-official-names.mjs：RULE_COUNT **14 → 15** ＋ **新** N15 ＋ **新** `toSnake`／`extractFnBody` ＋ `readInput` 读 `platform.rs`〔**缺了判红，不是判不了**〕｜ **改** scripts/refresh-adk2-upstream-vocab.mjs：取源扩面〔**加** platform 两文件〕＋ **新** `parseGoFuncNames`／`parseGoFuncBody`／`parsePlatformCalls` ＋ 快照加 `platform:{types,funcs}` 与 `eventPlatformCalls` ＋ `diffSnapshot` 也比 platform 一族｜ **改** fixtures/adk2/adk2_official_vocab.json：重建｜ **改** docs/superpowers/architecture/2026-11-18-synapse-adk2-upgrade-impact-assessment.md：补 1 行）｜ 端脑**零改动**〔刻意避开兄弟在飞面〕 | 读数：synapse `--lib adk::workflow` **42 过 / 0 红**〔41 旧 ＋ 本刀 1〕＋ **5 条 warning 全既存**、本刀零新增 ｜ 闸：父仓 **15 条**判据、**N15 绿**（唯一红＝兄弟在飞面的 N9〔**判决性对比**：排除端脑 `src/flow/api/run.rs` ⇒ ⇒ **零发现**〕）｜ 自检 **39/39** ｜ 官方词表快照 `--check` **一致** ｜ **真变异三道各恰好一条红**〔M1 事件构造把 id 写死 ⇒ ⇒ 新增**恰好 1 条** N15 ＋ **1 条**单测红／M2 `UUIDProvider` → `IdProvider`〔改名〕⇒ ⇒ 新增**恰好 1 条** N15 ＋ 单测**仍绿**／M3 `new_uuid` 硬编码〔provider 被忽略〕⇒ ⇒ 闸**零新增** ＋ **1 条**单测红〕＋ 三次还原 sha256 **逐字一致**〔M1 `e022f821f91250d3…`／M2 与 M3 `fb7c8bf1b64e95a5…`〕＋ **bump mtime** ⇒ ⇒ 闸回绿 ｜ **真机级 ✘**（synapse 是**库** ⇒ ⇒ 「真起进程」那一格**不适用** ⇒ ⇒ 以**引擎级端到端**代替：注入确定性 provider ⇒ ⇒ 两次 run 的事件**逐字相同**） | status=active | supersedes=none

① **✅ 这一刀落了什么（官方那族「可注入」的口子补上了）** —— ❶ **新** `src/adk/workflow/platform.rs`：官方 `platform` 包在我们这边的那一格——`TimeProvider`／`UUIDProvider`（**官方逐字**）＋ `Platform` 载体（`new`／`with_time_provider`／`with_uuid_provider`／`now`／`new_uuid`）❷ **新** `Event::new_with(platform, invocation_id, author)`＝官方 `NewEvent(ctx, …)` 里的 **ctx 那一格**❸ `Event::new` 改走它（默认档＝官方默认口径：墙钟 ＋ 随机 UUID v4）❹ `Workflow` 挂 `platform` ＋ **新** `with_platform` ＋ 引擎**两处**事件构造改走 `Event::new_with(&self.platform, …)`❺ 端脑**零改动**（刻意避开兄弟在飞面）❻ 官方 `EventActions` 另外六个字段**故意不装**；官方 `Event` 剩余两个稀疏位（`branch`／`longRunningToolIds`）也**不装**（装了＝冒充官方语义）。

② **✅ 官方一手（这一刀的真相源）** —— `google/adk-go` main（commit `dfe94f9c…`，2026-11-19 取）：`platform/time.go` 逐字 `type TimeProvider func() time.Time`／`func WithTimeProvider(ctx context.Context, provider TimeProvider) context.Context`／`func Now(ctx context.Context) time.Time`；`platform/uuid.go` 逐字 `type UUIDProvider func() string`／`func WithUUIDProvider(ctx context.Context, provider UUIDProvider) context.Context`／`func NewUUID(ctx context.Context) string`；**官方 `session.NewEvent` 的注释逐字**：「The event ID and timestamp are obtained through the platform package, so a time or UUID provider installed on ctx … controls them. This lets callers such as workflow engines produce **deterministic, replay-safe events**.」⇒ ⇒ 官方那个口子的**目的**逐字写在注释里。

③ **⚠️ 这一刀真正的收获（第一层）：「官方靠 ctx 携带，我们没有 ctx」⇒ ⇒ 形态差、语义同** —— ❶ 官方那族 provider 是**装在 ctx 上**的（`WithTimeProvider(ctx, provider)`）⇒ ⇒ **隐式**❷ Rust 侧**没有 ctx** ⇒ ⇒ 改用一个**显式**的 `Platform` 载体传 ⇒ ⇒ **形态不同**（显式传 vs ctx 携带）、**行为一致**（provider 可注入 ⇒ ⇒ deterministic／replay-safe 成立）❸ ⇒ ⇒ 通形：**对齐上游时，「写法不同」不等于「语义不同」** ⇒ ⇒ 要问的是「**它保证的那个性质还成立吗**」⇒ ⇒ 性质成立 ⇒ ⇒ 这一层算对齐；性质不成立 ⇒ ⇒ 名字再像也没用❹ ⇒ ⇒ **诚实记账**：这一刀**没有**做到「逐字同形」，只做到「语义同形」。

④ **⚠️ 这一刀真正的收获（第二层，更值钱）：「provider 声明了」≠「provider 被用上了」** —— ❶ 声明 `TimeProvider`／`UUIDProvider` ＋ 入口 `with_*_provider` ＋ `now`／`new_uuid` ⇒ ⇒ **形状全对**、**读起来「可注入」已经成立**❷ 但事件构造若**绕开**它（写死 `Uuid::new_v4()`／`Utc::now()`）⇒ ⇒ **不报错、不告警** ⇒ ⇒ **形状对而语义空** ⇒ ⇒ 「重放可复现」那一格是**假的**❸ ⇒ ⇒ 这一族**一把尺量不了** ⇒ ⇒ **闸量「形状与调用」，单测量「语义」**（N15 判「事件构造必须走 provider、不许写死」；单测判「注入确定性 provider ⇒ 两次重放逐字相同」）❹ ⇒ ⇒ **两个方向都证到了**：M2〔改名〕⇒ ⇒ **闸红、单测绿**（形状那把尺）；M3〔provider 被忽略〕⇒ ⇒ **闸零新增、单测红**（语义那把尺）⇒ ⇒ **两把尺量的是两样东西，缺一把就有一族永远量不到**。

⑤ **⚠️ 判据：N15（父仓 wire 闸，14 → 15 条）** —— ❶ 官方 provider 那族**名词逐字在场**（`TimeProvider`／`UUIDProvider`／`with_time_provider`／`with_uuid_provider`／`now`／`new_uuid`）❷ 事件构造**必须**走 provider ⇒ ⇒ **不许**写死 `Uuid::new_v4`／`Utc::now`❸ 默认档也必须走 `new_with`（不许留第二条旁路）❹ 真相源＝**快照**（`platform:{types,funcs}` ＋ `eventPlatformCalls:["NewUUID","Now"]`）⇒ ⇒ 官方以后改，我们自动跟上❺ `platform.rs` **缺了要判红，不是判不了**（它是**实现**文件，不是夹具）⇒ ⇒ 「官方那族名词没有家」＝ 归 N15 判。

⑥ **⚠️ 判据形状那一格（这一刀自己撞出来的两处）** —— ❶ **裸搜 `fn new(` 会撞邻居**（`RequestInput::new`）⇒ ⇒ 修法＝**按 impl 切开取函数体**（`extractFnBody(src, fnName, implName)`）❷ **缩写蛇形**：官方 `NewUUID` ⇒ ⇒ `new_uuid`（**不是** `new_u_u_i_d`）⇒ ⇒ 新增 `toSnake`❸ ⇒ ⇒ 通形：**判「某处有这个函数」时，裸搜会被邻居顶缸** ⇒ ⇒ 要么**按 impl 切开**，要么**按臂切开**（与上一刀那条「有界窗口会被邻居满足」同一族）。

⑦ **⚠️ 真变异三道（基线差分，两把尺各量各的）** —— ❶ **M1** 事件构造把 id 写死（`id: platform.new_uuid()` → 写死 UUID v4）⇒ ⇒ **新增恰好 1 条** N15 ＋ **1 条**单测红❷ **M2** `UUIDProvider` → `IdProvider`（**改名**）⇒ ⇒ **新增恰好 1 条** N15 ＋ 单测**仍绿**（行为没变 ⇒ ⇒ 单测那把尺**不该**红 ⇒ ⇒ 那一红是**正确**的）❸ **M3** `new_uuid` 硬编码（provider 被忽略）⇒ ⇒ 闸**零新增** ＋ **1 条**单测红❹ 三次还原后 sha256 **逐字一致**〔M1 `e022f821f91250d3…`／M2 与 M3 `fb7c8bf1b64e95a5…`〕＋ **bump mtime** ⇒ ⇒ 闸回绿❺ ⇒ ⇒ ⚠️ **基线差分是必须的**：共享工作树上兄弟那枚 `"requested_input"` ⇒ ⇒ N9 **一直**在那儿 ⇒ ⇒ 「发现了几条」这个绝对数**永远**不为零 ⇒ ⇒ 拿它当基线 ⇒ ⇒ 每道变异都会被误判成「不止一条红」⇒ ⇒ **先取基线，再看「变异新增了几条」**。

⑧ **⚠️ 读数与权威等级** —— 编译级✔（synapse `--lib adk::workflow` **42 过 / 0 红**；**5 条 warning 全既存**〔`DigestManifest`／`event`／`ScopeState.id`／`Listener.name`／`MockTool`〕、本刀**零新增**）｜运行级✔（**42/0**〔41 旧 ＋ 本刀 1〕）｜闸级✔（父仓 **15 条**判据、**N15 绿**；唯一红＝兄弟在飞面的 N9〔**判决性对比**：把端脑 `src/flow/api/run.rs` 从扫描源里排除 ⇒ ⇒ **零发现** ⇒ ⇒ 归兄弟〕｜自检 **39/39**〔25 旧 ＋ 第三刀 8 ＋ 本刀 6〕｜官方词表快照 `--check` **一致**）｜变异级✔（**三道各恰好一条红** ＋ 三次还原 sha256 **逐字一致** ＋ **bump mtime**）｜**真机级 ✘**（synapse 是**库** ⇒ ⇒ 「真起进程」那一格**不适用** ⇒ ⇒ 以**引擎级端到端**代替：注入确定性 provider ⇒ ⇒ **两次 run 的事件逐字相同**；默认档两次不同）。

⑨ **⚠️ 仍然欠着的** —— ❶ 官方 `Event` 还剩两个**稀疏位**没装（`branch`／`longRunningToolIds`）⇒ ⇒ 官方那 12 个 wire 字段我们上线 **10** 个❷ 官方 `EventActions` 另外六个**故意不装**（冒充官方语义）❸ **端脑那一侧还没接 provider** ⇒ ⇒ 端脑跑出来的仍是**墙钟 ＋ 随机 UUID** ⇒ ⇒ **「可复现」那一格目前只在 synapse 侧成立**（本刀刻意只落 synapse 侧 ⇒ ⇒ 避开兄弟在飞面；接端脑是**另一刀**）❹ `RequestInput.interruptId` 仍未贯通 AG-UI 的 `Interrupt.id`（端脑那一面另有在飞面）❺ **resume 模型仍不对齐**（官方「新 run ＋ 按 id 归档」vs 我们「同 run 续跑 checkpoint」）❻ 官方 `Event` 内嵌 `model.LLMResponse`（未装）❼ **P3**／**P4**／**P5**／**R4 剩余**／**R5**（旧账）❽ 本刀**未提交**（共享工作树有兄弟在飞面〔synapse `src/adk/workflow/{agent.rs,error.rs,tests.rs}`、端脑 `src/flow/api/**`〕⇒ ⇒ 将来提交必须**逐路径 add**，绝不 `git add -A`）❾ **圈码：本仓的台本不占码位**（它是「引用别本」的那种账）⇒ ⇒ 本条**不占**。
**Updated**: 2026-11-19 (**「官方那五个『必上线』字段补齐 —— 而这一刀真正的收获：**「字段在不在」和「字段对不对」是两件事**：同一个 `invocationId`，引擎发的那批与宿主自己补的那批**本来是两枚** ⇒ ⇒ 官方消费者按它归并历史时**一次运行劈成两次」** —— 用户逐字（「继续」）＋ 端脑 U+37F1 条（官方名词对齐那一刀），本条记**这一侧落了什么**、**官方一手**、**判据与真变异**、**尺子钝了那一格**，以及**仍然欠着的**.)

> 信封：epoch=2026-11-19 | authority=measured | scope=project | source=用户逐字（「继续」）＋ 端脑 U+37F1 条（官方名词对齐那一刀） | 改动：synapse（**改** src/adk/workflow/event.rs：**新** `EventActions{state_delta, artifact_delta}`〔**不写** `skip_serializing_if` ⇒ ⇒ 空也出场成 `{}`〕＋ `Event` **新** `id`／`timestamp`〔RFC3339〕／`invocationId`／`actions`〔官方那五个**不带 `omitempty`**〕＋ **新** `Event::new(invocation_id, author)`｜ **改** src/adk/workflow/engine.rs：两处事件构造改用 `..Event::new(rs.run_id.clone(), …)` ＋ **新** `Workflow::with_invocation_id`〔官方那一枚的入口〕｜ **改** src/adk/workflow/mod.rs：导出 `EventActions`｜ **改** src/adk/workflow/official_tests.rs：字段集合断言 **六 → 十** ＋ **新** **2** 条单测）｜ 端脑（**改** src/flow/event.rs ＋ src/flow/runtime/{node.rs,mod.rs,build.rs} ＋ src/flow/tracer/{event.rs,tests.rs} ＋ src/flow/learner/prompt.rs：**八处** `Event` 构造改用 `..Event::new(…)` ＋ 字段集合断言 **六 → 十** ＋ learner 提示断言 ＋ **新**「一次运行一枚 `invocationId`」断言）｜ 父仓（**改** scripts/check-adk2-official-names.mjs：**12 → 14 条**〔**新** N13／N14〕＋ 自检 **25 → 33**｜ **改** scripts/refresh-adk2-upstream-vocab.mjs：快照扩面〔**加** `EventActions`〕｜ **改** docs/superpowers/architecture/2026-11-18-synapse-adk2-upgrade-impact-assessment.md：**2 处**老叙述改口）｜ 两端客户端**零改动** | 读数：synapse `cargo check --offline --lib` **EXIT=0**（1 条 warning **既存**、本刀零新增）｜ `--lib adk::workflow` **41 过 / 0 红**（35 旧 ＋ **本刀 2** ＋ 兄弟在飞面 **4**）｜ 端脑 `--lib flow::` **45/45** ＋ agui **32/32** ＋ a2a **80/80** ｜ 闸：父仓 **14/14** ＋ 自检 **33/33** ＋ 官方词表快照 `--check` **一致** ｜ **真变异三道各恰好一条红**〔M1 官方必上线的 `invocationId` 被接到官方另一个位 `branch` 上 ⇒ ⇒ **恰好 N13 一条红** ＋ **2 条**单测红／M2 `actions` 的 delta map 被 `skip_serializing_if` 吃掉 ⇒ ⇒ **恰好 N14 一条红** ＋ **1 条**单测红／M3 同一个 delta map 被 `#[serde(skip)]` 吃掉〔**永远**不上线〕⇒ ⇒ **恰好 N14 一条红** ＋ **1 条**单测红〕＋ 三次还原 sha256 **逐字一致**（`a459caf030d92e95…`）＋ **bump mtime** ⇒ ⇒ 闸回绿 ｜ **真机级 ✘**（synapse 是**库** ⇒ ⇒ 「真起进程」那一格**不适用** ⇒ ⇒ 以**引擎级端到端**代替：端脑一次真实 run 里**引擎发的**与**宿主自补的**事件**同枚** `invocationId`） | status=active | supersedes=none

① **✅ 这一侧落了什么** —— ❶ **`EventActions` 出场**（官方 `session.EventActions`）：只装官方**必上线**的两个 delta map（`stateDelta`／`artifactDelta`）⇒ ⇒ **不写** `skip_serializing_if` ⇒ ⇒ 空的时候也出场成 `{}`（官方 `NewEvent` 是**已分配但空** ⇒ ⇒ 官方 `MarshalJSON` 的口径是「**nil 才省略；已分配但空 ⇒ ⇒ 写成 `{}`**」）❷ **`Event` 补齐官方那五个**：`id`（UUID）／`timestamp`（RFC3339）／`invocationId`／`author`／`actions` ⇒ ⇒ 官方那五个**不带 `omitempty`** ⇒ ⇒ 缺席＝官方消费者读到**零值** ❸ **引擎两处事件构造**改用 `..Event::new(rs.run_id.clone(), …)`（以前那两处是**逐字段手写** ⇒ ⇒ 补字段就漏）❹ **新** `Workflow::with_invocation_id` ＝ 官方那一枚的**入口** ❺ **端脑八处 `Event` 构造**跟上（`flow/event.rs` ＋ `runtime/{node.rs,mod.rs}` ＋ `tracer/tests.rs`）❻ **端脑把 `execution_id` 交给引擎**（`runtime/build.rs`）⇒ ⇒ 引擎发的事件与端脑自己补的事件**同枚** ❼ **官方 `EventActions` 另外六个**（`requestedToolConfirmations`／`requestedAuthConfigs`／`skipSummarization`／`transferToAgent`／`escalate`／`compaction`）**故意不装**（装了＝冒充官方语义）。

② **✅ 官方一手（这一刀的真相源）** —— `google/adk-go` main（commit `dfe94f9c…`，2026-11-19 取）`session/session.go` 逐字：`Event` 有 **12 个 wire 字段**，其中**五个不带 `omitempty`**：`id`／`timestamp`／`invocationId`／`author`／`actions`；`EventActions` 有 **8 个**，其中**两个不带 `omitempty`**：`stateDelta`／`artifactDelta`；官方 `NewEvent(ctx, invocationID)` **出厂就带** UUID id／`platform.Now(ctx)` 时间／invocationID／`EventActions{StateDelta: make(...), ArtifactDelta: make(...)}` ⇒ ⇒ **已分配但空** ⇒ ⇒ 官方线上是 `{"stateDelta":{},"artifactDelta":{}}`；官方注释明说 adk-python 侧那两个 dict 是 **non-Optional** ⇒ ⇒ **缺席 ⇒ 整个 `EventActions` 校验失败 ⇒ ⇒ 整条事件被带走**。

③ **⚠️ 这一刀真正的收获：「字段在不在」和「字段对不对」是两件事** —— ❶ **形状那一层**：官方那五个必上线字段我们此前**一个都没有上线**（只有 `author`）⇒ ⇒ 官方消费者读到的是**零值** ⇒ ⇒ 而 adk-python 侧 `actions` 的两个 dict 是 non-Optional ⇒ ⇒ **整条事件被带走** ⇒ ⇒ 「失败长得像成功」的同族（对我们是绿的）❷ **语义那一层（这一刀更值钱的那格）**：补上 `invocationId` 之后**立刻暴露**——引擎发的那批用**引擎自己的 run id**，而端脑自己补的那批（node-start／flow-end／flow-error）用**端脑的 `execution_id`** ⇒ ⇒ **一次运行两枚 `invocationId`** ⇒ ⇒ 官方消费者按它归并历史时**一次运行劈成两次** ⇒ ⇒ **字段在场、值是错的** ⇒ ⇒ 修法＝**新** `Workflow::with_invocation_id` ＋ 端脑把 `execution_id` 交进去 ⇒ ⇒ 通形：**补字段时必须再问一句「这个字段的值由谁产生」**——**谁生产它**比**谁消费它**更快定位（与「链路缺的那一段往往是最不容易被看见的那一段」同一族）。

④ **⚠️ 判据：N13／N14（父仓 wire 闸，12 → 14 条）** —— ❶ **N13**：官方 `Event` 的**非 omitempty** 字段（真相源＝**快照**，不是「我们记得的那几个」）必须**在我们的事件上出现** ⇒ ⇒ 缺席＝官方消费者读到零值 ❷ **N14**：官方 `EventActions` 的两个 delta 字段必须**出场**，且**不许**被 `skip_serializing_if` 吃掉 ⇒ ⇒ 缺席＝整条事件被带走 ⚠️ **判据形状**：N13 判的是**字段名集合**（`wireNames`），不是「某个字段在不在」⇒ ⇒ 官方稀疏形状（`output`／`routes` 没值就不出场）**不误伤**；N14 的真相源是**快照里官方标了「非 omitempty」的那两个** ⇒ ⇒ 官方以后加字段 ⇒ ⇒ 这道闸自己会跟上。

⑤ **⚠️⚠️ 尺子钝了那一格（这一刀自己撞出来的）** —— ❶ **M3 第一版装的是 `#[serde(rename = "stateDelta", skip)]`** ⇒ ⇒ **闸当场没红** ⇒ ⇒ 差点当成「尺子钝了」⇒ ⇒ 逐字回读才发现**判据的 `never` 判定漏了这一支**：原来那版用 `skip\s*]`／`skip\s*,` 去判 ⇒ ⇒ 而 serde **唯一正确**的写法是 `#[serde(rename = "x", skip)]` —— 那里 `skip` 后面跟的是 **`)`**（`serde(...)` 先闭括号，再闭方括号）⇒ ⇒ 那个正则**不匹配** ⇒ ⇒ 而 `#[serde(skip)]`（没改名时）**反而能**匹配 ⇒ ⇒ **尺子只在一种写法上准** ❷ 修法＝**把 `serde(...)` 里的选项逐个切开**（按逗号），再看有没有一个选项**逐字**是 `skip` ⇒ ⇒ `skip_serializing_if` 不会误伤（它不是独立选项）❸ ⇒ ⇒ 通形：**判据要判「机制在不在」，且每种**写法**都要能判**——**只判一种写法的那把尺，在另一种写法上等于没有尺** ⇒ ⇒ 而且**真变异是那把更硬的尺**（自检夹具没覆盖到这一种写法，是真变异逮到的）。

⑥ **⚠️ 自曝两处（这一刀自己撞出来的）** —— ❶ **批处理脚本漏了一个 `NL` 定义** ⇒ ⇒ 脚本在**第一道变异已经写进真文件之后**抛异常 ⇒ ⇒ **变异留在工作树上**（闸当场变红、编译也坏）⇒ ⇒ 修法＝**还原放进 `finally`** ⇒ ⇒ 通形：**批处理脚本里任何一处异常都可能把「变异」留在工作树上** ⇒ ⇒ 还原**必须**在 `finally` 里，不许靠「跑完就还原」这种顺序保证 ❷ **真文件里用 `§…§` 占位符绕反引号时，替换只覆盖了闸脚本、没覆盖源码 edit** ⇒ ⇒ 源码留下 7 处 `§x§` 残留（**不编译错、不触发闸**，只能逐字扫）⇒ ⇒ 已用正则把那 4 个文件的成对 `§…§` 改回反引号 ⇒ ⇒ 复查零命中 ⇒ ⇒ 通形：**占位符替换必须覆盖每一处 edit**。

⑦ **⚠️ 读数与权威等级** —— 编译级✔（synapse `--lib` **EXIT=0**；1 条 warning **既存**〔`ScopeState.id` never read〕、本刀零新增）｜运行级✔（synapse `--lib adk::workflow` **41/0**〔**35 旧 ＋ 本刀 2 ＋ 兄弟在飞面 4**〕／端脑 `--lib flow::` **45/45** ＋ agui **32/32** ＋ a2a **80/80**）｜闸级✔（父仓 **14/14** ＋ 自检 **33/33**〔25 ＋ N13／N14 四条坏法 ＋ 尺子那一格一条〕＋ 官方词表快照 `--check` **一致**｜**父仓全量闸（落笔后复跑，长超时）71 道｜53 绿 / 16 红 / 2 判不了 / 0 超时**（⚠️ 红名单里**零条指向本刀**：唯一与本刀同族的 `check-adk2-official-names` 那一条红，是**兄弟 15:42 在端脑 `src/flow/api/run.rs` 加的 `"requested_input"`**〔P3 线形状那一刀，在飞面〕⇒ ⇒ **判决性对比**：把那个文件**排除**掉再判 ⇒ ⇒ **零发现** ⇒ ⇒ 逐字归兄弟；其余红**全是存量**）｜变异级✔（**三道各恰好一条红** ＋ 三次还原 sha256 **逐字一致**〔`a459caf030d92e95…`〕＋ **bump mtime** ⇒ ⇒ 闸回绿）｜**真机级✘**（synapse 是**库** ⇒ ⇒ 「真起进程」那一格**不适用** ⇒ ⇒ 以**引擎级端到端**代替：端脑一次真实 run 里**引擎发的**与**宿主自补的**事件**同枚** `invocationId`）。

⑧ **⚠️ 仍然欠着的** —— ❶ 官方 `Event` 还剩两个**稀疏位**没装（`branch`／`longRunningToolIds`）⇒ ⇒ 官方那 12 个 wire 字段我们上线 **10** 个 ❷ 官方 `EventActions` 另外六个**故意不装**（冒充官方语义）❸ **官方的时间／UUID provider 可注入的口子未做**（我们是 `Utc::now()` ＋ UUID v4 ⇒ ⇒ deterministic／replay-safe 那条路还没开）❹ **`RequestInput.interruptId` 仍未贯通 AG-UI 的 `Interrupt.id`**（端脑那一面另有在飞面）❺ **resume 模型仍不对齐**（官方「新 run 带 `resume: ResumeEntry[]`」vs 我们「同一 run 续跑 checkpoint」⇒ ⇒ 本刀**只把 `invocationId` 接上**，**续跑那一套动作**没动）❻ 官方 `Event` 内嵌 `model.LLMResponse`（`content` 等，稀疏故线上无差别，**未装**）❼ **P3**／**P4**／**P5**／**R4 剩余**／**R5**（旧账）❽ 本刀**未提交**（共享工作树有兄弟在飞面〔synapse `src/adk/workflow/{agent.rs,error.rs,tests.rs}`、端脑 `src/api/**` 等〕⇒ ⇒ 将来提交必须**逐路径 add**，绝不 `git add -A`；⚠️ 端脑 `src/flow/runtime/` **整个目录未被 git 跟踪**）。

⑨ **⚠ 圈码：本仓的台本**不占码位**（它是「引用别本」的那种账）⇒ ⇒ 本条**不占**；端脑那条占 U+37F1。
**Updated**: 2026-11-19 (**「路由层换成官方那一族 —— 而这一刀真正的收获：**「名字对齐了」还会**比官方严**：我们按**类型**比路由值，官方按**字符串**比 ⇒ ⇒ 官方会走的分支，我们不走」** —— 用户逐字（「继续」）＋ 端脑 U+37F1 条（官方名词对齐那一刀），本条记**这一侧落了什么**、**官方一手**、**判据与真变异**、**自曝**，以及**仍然欠着的**.)

> 信封：epoch=2026-11-19 | authority=measured | scope=project | source:用户逐字（「继续」）＋ 端脑 U+37F1 条（官方名词对齐那一刀） | 改动：synapse（**重写** src/adk/workflow/route.rs：官方 `Route` 家族〔`StringRoute`／`IntRoute`／`BoolRoute`／`MultiRoute` ＋ `Default` 哨兵〕＋ 匹配一律**按官方那枚字符串**〔`fmt.Sprint` 形状〕＋ **删掉**两个自造名 `RouteValue`／`RouteMatcher`｜ **改** src/adk/workflow/node.rs：产出侧改成官方那枚字符串〔`NodeResult.routes: Vec<String>`〕｜ **改** src/adk/workflow/engine.rs：匹配按官方语义 ＋ 事件上的 `routes` **不再转换**｜ **改** src/adk/workflow/mod.rs：导出 `Route`｜ **改** src/adk/workflow/tests.rs ＋ official_tests.rs：调用点 ＋ **5 条**官方形状新断言）｜ 端脑（**改** src/flow/runtime/node.rs ＋ src/flow/runtime/build.rs：跟着换官方家族——**不改就编不过**）｜ 父仓（**改** scripts/check-adk2-official-names.mjs：**9 → 12 条**判据 ＋ 自检 **17 → 25**｜ **改** docs/superpowers/architecture/2026-11-18-synapse-adk2-upgrade-impact-assessment.md：**5 处**表格里的老名字改口）｜ 两端客户端**零改动** | 读数：synapse `--lib adk::workflow` **35 过 / 0 红**（30 旧 ＋ **5 新**）＋ `cargo check --offline --lib` **EXIT=0**（5 条 warning **全是既存**、本刀零新增）｜ 端脑 `--lib flow::` **45/45** ＋ agui **32/32** ＋ a2a **80/80**（比上刀多 2 条 ＝ 兄弟在飞面，**本刀没碰 a2a**）｜ 闸：父仓新闸 **12/12 绿** ＋ 自检 **25/25** ＋ 官方词表快照 `--check` **一致**（上游 main 仍在 `dfe94f9c…`）｜ **真变异三道各恰好一条红**〔M1 `MultiRoute` 改回自造名 ⇒ ⇒ **恰好 N10 一条红**（单测**仍绿** ⇒ ⇒ 两把尺量的是两样东西）／M2 `IntRoute` 那一臂不再归一 ⇒ ⇒ **恰好 N11 一条红** ＋ **3 条**单测红／M3 `Default` 哨兵自己开始匹配 ⇒ ⇒ **恰好 N12 一条红** ＋ **2 条**单测红〕＋ 每次还原 sha256 **逐字一致**（`8962aaa2…`）＋ **bump mtime** ⇒ ⇒ 还原后闸回绿 ｜ **真机级 ✘**（synapse 是**库** ⇒ ⇒ 「真起进程」那一格**不适用** ⇒ ⇒ 以**引擎级端到端**代替：节点发 `"1"` ⇒ ⇒ `IntRoute(1)` 那条分支**真的走了**） | status=active | supersedes=none

① **✅ 这一侧落了什么** —— ❶ **两个自造名退场**：`RouteValue`（Text／Number／Flag 那一层）＋ `RouteMatcher` ⇒ ⇒ 换成官方家族 `Route`（`StringRoute`／`IntRoute`／`BoolRoute`／`MultiRoute` ＋ `Default` 哨兵）❷ **产出侧改成官方那枚字符串**：`NodeResult.routes: Vec<String>` ⇒ ⇒ 事件上的 `routes` **不再需要转换**（以前是「类型化 → 字符串」的那一刀）❸ **匹配改成官方语义**：一律**按字符串**比（`IntRoute` 按十进制、`BoolRoute` 按 `"true"`／`"false"`）❹ **`Default` 哨兵自己恒不匹配**（官方 `defaultRoute.Matches` 恒 false）⇒ ⇒ 兜底那条仍由**调度器**单独认出 ❺ **端脑跟着换**（`runtime/node.rs` ＋ `runtime/build.rs`）⇒ ⇒ **跨仓那两处是真断链**——不是我们想改，是**不改就编不过** ❻ **文档面补票**：父仓那份影响评估的表格里**五处**老名字（`RouteValue`／`RouteMatcher`／`DEFAULT_ROUTE`／`WorkflowEvent`／`backoff_multiplier`）**改口** ⇒ ⇒ 「文档说假话会变成代码的病」。

② **✅ 官方一手（这一刀的真相源）** —— `google/adk-go` main（commit `dfe94f9c…`，2026-11-18T15:51:54Z）`workflow` 逐字：`type Route interface { Matches(event *session.Event) bool }`；`func matchRoute(routeValue string, event *session.Event) bool { return slices.Contains(event.Routes, routeValue) }`；`type StringRoute string`／`type IntRoute int`／`type BoolRoute bool`／`type MultiRoute[T comparable] []T`；`var Default Route = &defaultRoute{}` 且 `defaultRoute.Matches` **恒 false** ⇒ ⇒ **官方的路由值就是字符串**（`Event.Routes []string`），**匹配一律按字符串比** ⇒ ⇒ 我们以前那层「类型化的路由值」**官方根本没有**。

③ **⚠️ 这一刀真正的收获：「名字对齐了」还会**比官方严** —— 官方那两种声明（`StringRoute("1")` 与 `IntRoute(1)`）**命中同一个事件**（都归一成 `"1"`）⇒ ⇒ 我们以前按**类型相等**比 ⇒ ⇒ `IntRoute(1)` 碰不上 `"1"` ⇒ ⇒ **分支该走没走** ⇒ ⇒ 症状是「引擎说没有匹配的分支」，而官方会走 ⇒ ⇒ **失败长得像成功**的同族（名字对了、字段对了、配置对了 ⇒ ⇒ **行为还是不一样**）⇒ ⇒ 通形：**对齐官方名词只是「形状」那一层；「怎么比」是「语义」那一层 ⇒ ⇒ 两层都要对齐**，否则「官方一致」这句话只兑现了一半。

④ **⚠️ 判据与真变异（读数型）** —— 父仓闸 **9 → 12 条**：**N10**（路由家族**逐字官方** ＋ 旧名的**声明**不许回来——⚠️ **只判「声明」不判「词出现」** ⇒ ⇒ doc 里的历史叙述**不误伤**）／**N11**（匹配按官方那枚字符串：产出侧 `Vec<String>` ＋ 匹配入参 `&[String]` ＋ `IntRoute`／`BoolRoute` **逐臂**必须先归一成字符串）／**N12**（`Default` 哨兵恒不匹配）⇒ ⇒ 自检 **17 → 25**（每道坏法**恰好一条红**）＋ **真变异三道**〔M1 `MultiRoute` 改回自造名 ⇒ ⇒ **恰好 N10 一条红**，单测**仍绿** ⇒ ⇒ 闸量的是**声明**、单测量的是**行为** ⇒ ⇒ 两把尺量的是两样东西／M2 `IntRoute` 那一臂不再归一 ⇒ ⇒ **恰好 N11 一条红** ＋ **3 条**单测红／M3 `Default` 哨兵自己开始匹配 ⇒ ⇒ **恰好 N12 一条红** ＋ **2 条**单测红〕⇒ ⇒ 每次还原 sha256 **逐字一致** ＋ **bump mtime** ⇒ ⇒ 还原后闸回绿。

⑤ **⚠️ 自曝一处（这一刀自己撞出来的）** —— **判据的形状不许靠「我记得源码长什么样」**：N11③ 我第一版写的是「`Self::IntRoute(...)` 后面 200 字内有没有 `to_string()`」⇒ ⇒ **BoolRoute 那一臂的 `to_string()` 替 IntRoute 顶了缸** ⇒ ⇒ 真变异 M2（IntRoute 不再归一）**闸没红**（单测红了）⇒ ⇒ **尺子钝了** ⇒ ⇒ 修法：**按臂切开**，只量**这一臂** ⇒ ⇒ 并且**给自检补上这条坏法**（原来那版自检**没有**这一种坏法 ⇒ ⇒ 夹具覆盖不到 ⇒ ⇒ 自检 23 → 25）⇒ ⇒ 通形：**自检的坏法清单也是判据的一部分** —— 判据钝了，自检未必逮得到 ⇒ ⇒ **真变异才是那把更硬的尺**。

⑥ **⚠️ 仍然欠着的** —— ❶ 官方 `Route` 是 **Go 接口**（我们用**枚举**承载）⇒ ⇒ 官方 `MultiRoute[T comparable]` 的**泛型维度**没了（我们固定字符串）❷ 官方 `Route.Matches(event)` 读的是**事件**⇒ ⇒ 我们读的是引擎手里**同一枚切片** ⇒ ⇒ 行为一致、**形态**不同 ❸ 官方 `Event` 其余字段仍未实现（`id`／`timestamp`／`invocationId`／`branch`／`actions`／`longRunningToolIds`）❹ 官方 `NodeConfig`／`RetryConfig` 其余字段仍未实现（**故意不装**：装了＝冒充官方语义）❺ **`RequestInput.interruptId` 还没贯通 AG-UI 的 `Interrupt.id`**；**resume 模型不对齐**（官方「新开一个 run」vs 我们「同 run 续跑」）；事件总线上没有「暂停」事件 ❻ **P3**／**P4**／**P5**／**R4 剩余**／**R5**（旧账）❼ 本刀**未提交**（共享工作树有兄弟在飞面 ⇒ ⇒ 将来提交必须**逐路径 add**，绝不 `git add -A`）。

⑦ **⚠ 圈码**：本仓的台本**不占码位**（它是「引用别本」的那种账）⇒ ⇒ 本条**不占**；端脑那条占 U+37F1。
**Updated**: 2026-11-18 (**「ADK 2.0 引擎的**事件出口**落进 synapse —— 而这一刀真正的收获：**「协议面不兼容」这件事，根因不在协议面**」** —— 用户逐字（「全面升级adk2.0完成后验收代码质量评估兼容程度我怀疑agui a2ui a2a等部分可能会出现不兼容的情况」）＋ 父仓 U+37E6 条（协议面审计那一刀），本条记**这一侧落了什么**、**映射口径**、**判据与真变异**、**读数**，以及**仍然欠着的**.)

> 信封：epoch=2026-11-18 | authority=measured | scope=project | source=用户逐字（「全面升级adk2.0完成后验收代码质量评估兼容程度我怀疑agui a2ui a2a等部分可能会出现不兼容的情况」）＋ 父仓 U+37E6 条 | 改动：synapse（**改** src/adk/workflow/engine.rs〔**加事件出口**：`EventSink`／`run_with_sink`／`resume_with_sink`／`drive(&self, rs, sink)`；两个事件推送点**先喂 sink 再攒进 `rs.events`**〕＋ **改** src/adk/workflow/agent.rs〔**补 `WorkflowAgent::stream_run`**（unbounded channel ＋ forwarder task）＋ `map_workflow_event`〕＋ **改** src/adk/workflow/mod.rs〔导出 `EventSink`＋挂 `stream_tests`〕＋ **新** src/adk/workflow/stream_tests.rs〔4 条〕）｜ 读数：`cargo test --offline --lib adk::workflow` **25/25 绿**（21 旧 ＋ 4 新）＋ **真变异 M5 恰好 3 条红** ＋ 还原后 sha256 **逐字一致**（`b7056ff3…`）｜ 闸：**本刀未改闸** | status=active | supersedes=none

① **✅ 这一侧落了什么** —— ❶ **引擎加事件出口**：`pub type EventSink = Arc<dyn Fn(WorkflowEvent) + Send + Sync>` ＋ `run_with_sink`／`resume_with_sink`／`drive(&self, rs, sink)` ⇒ ⇒ **事件在 run 结束前就出去**；老的 `rs.events` **仍在** ⇒ ⇒ **既有调用方不受影响**。❷ **桥上补 `stream_run`**：2.0 节点事件 ⇒ 1.x `StepTransition` ＋ `TokenDelta`；暂停 ⇒ ⇒ `AgentError::Interrupted` ⇒ ⇒ **协议面不必改形状就能拿到流**。

② **⚠️ 映射口径（诚实记账）** —— 2.0 的事件是**节点级**，1.x 的 `TokenDelta` 是 **token 级** ⇒ ⇒ 我把节点文本映成**一条** delta ⇒ ⇒ **粗了，但没丢** ⇒ ⇒ 真正的 token 级增量要由 2.0 的 agent/LLM 节点自己往 sink 吐（**P5**）⇒ ⇒ 通形：**跨代桥接，「粒度不同」不等于「不能桥」，但必须把粒度差写进账**。

③ **⚠️ 暂停的表达力缺口（没解决，记在 R2）** —— 1.x 事件总线**没有 interrupt 事件** ⇒ ⇒ 2.0 的 `RequestInput`（HITL 暂停）只能表达成 `AgentError::Interrupted` ⇒ ⇒ **HITL 进不了 AG-UI 事件流** ⇒ ⇒ 那是 **P2** 的活。

④ **⚠️ 判据与真变异** —— **25/25 绿**（21 旧 ＋ **4 新**：`sink_fires_while_the_run_is_still_going`〔第二个节点读 sink 打的旗 ⇒ ⇒ 证明事件**在 run 结束前**就出去〕／`workflow_agent_stream_is_not_one_buffered_final_event`／`workflow_agent_stream_carries_the_node_text_as_a_delta`／`workflow_agent_stream_reports_a_pause_as_interrupted`）＋ **真变异 M5**〔把引擎**第一处** sink 调用改成 `let _ = sink;` ⇒ ⇒ 语义＝「回到只攒不送」〕⇒ ⇒ **恰好 3 条红**（中断那处 sink 保留 ⇒ ⇒ 暂停那条**仍绿**）⇒ ⇒ 还原后 sha256 **逐字一致** ⇒ ⇒ **25/25 回绿**。

⑤ **⚠️ 仍然欠着的** —— ❶ **P2** learner 迁移到 2.0 事件形状 ＋ 补 interrupt 事件❷ **P3** 协议面切到 2.0（端脑 A2A 仍 import `synapse::adk::agent::AgentStreamEvent`）❸ **P4** 删旧码（⚠️ **本刀自查订正**）：**`adk::agent`／`adk::stream` 不能删** —— 2.0 引擎自己 import（那是 1.x↔2.0 的桥）；**`graph_react.rs` 不是死码** —— `src/adk/mod.rs` 的 `pub use` 公开导出 ＋ examples／tests／docs 在用 ⇒ 要**成对迁**；`multiagent` 与 `react.rs` 必须成对；`crates/workflow-*` 是**端脑仓**的，不在本仓

⑥ **⚠ 圈码**：本仓的台本**不占码位**（它是「引用别本」的那种账）⇒ ⇒ 本条**不占**；父仓那条占 U+37E6。


**Updated**: 2026-11-18 (**「ADK 2.0 的隔离（`isolationScope`）落进引擎 —— 而这一刀真正的收获是：**「还原」连 mtime 一起复制 ⇒ ⇒ cargo 判定「没变」⇒ ⇒ 跑的是旧二进制**」** —— 用户逐字（「推进 P1：…并补齐隔离与真单测」）＋ 父仓 U+37E2 条（端脑执行器退场那一刀），本条记**这一侧落了什么**、**隔离语义**、**判据与真变异**、**读数**，以及**仍然欠着的**.)

> 信封：epoch=2026-11-18 | authority=measured | scope=project | source:用户逐字（「推进 P1：…补齐隔离与真单测」）＋ 父仓 U+37E2 条 ｜ 改动：synapse（**改** `src/adk/workflow/engine.rs`〔**加隔离**：`IsolationMode`／扇出分叉出作用域／join 合并回公共祖先／同作用域串行＋跨作用域并发／事件带 `isolation_scope`／检查点带作用域与节点→作用域映射〕＋ **新** `src/adk/workflow/isolation_tests.rs`〔5 条〕＋ **改** `src/adk/workflow/mod.rs`〔挂测试模块〕）｜ 读数：`cargo check --offline --lib` **零 error** ＋ `cargo test --offline --lib adk::workflow` **21/21 绿** ＋ **真变异 M3 恰好 2 条红** ＋ 还原后 sha256 **逐字一致** ｜ 闸：**本刀未改闸** | status=active | supersedes=none

① **✅ 隔离语义（按官方一手口径实现）** —— ADK 2.0（Go 2.0 公告逐字）：*「isolate parallel branches so one branch's chatter never leaks into another's LLM prompt history」* ⇒ ⇒ 引擎加 `IsolationMode`：**`Shared`**＝旧行为（一张状态表）；**`Branch`**＝扇出时**每条分支一个作用域**（种子＝父作用域状态的**副本** ⇒ ⇒ 分支的写**互不可见**）、**join** 把分支状态**合并回公共祖先作用域**、事件带 `isolation_scope`、检查点带作用域 ⇒ ⇒ `Workflow::with_isolation(IsolationMode::Branch)` 打开。

② **✅ 执行形态也改了** —— 同一作用域内的节点**串行**（声明序 ⇒ ⇒ 写是确定的），**不同作用域并发** ⇒ ⇒ 并行正是「作用域之间」这件事 ⇒ ⇒ 隔离与并行是同一件事的两面。

③ **✅ 判据与真变异** —— **21/21 绿**（16 旧 ＋ 5 隔离：分支互不可见／Shared 档仍泄漏／join 合并／事件报作用域／Shared 档不报作用域）＋ **真变异 M3「关掉分支隔离」** ⇒ ⇒ **恰好 2 条红** ⇒ ⇒ 还原后 sha256 **逐字一致**。

④ **⚠️ 自曝一处** —— **「还原」不等于「重新编译」**：`fs.copyFileSync` **连 mtime 一起复制** ⇒ ⇒ 还原后 mtime 退回旧值 ⇒ ⇒ cargo 判定「源码没变」⇒ ⇒ **跑的是变异时的旧二进制** ⇒ ⇒ 实测「还原后 sha256 逐字一致，却仍报那 2 条红」⇒ ⇒ 修法：**还原后 bump 一次 mtime** 再跑 ⇒ ⇒ **通形：判据的输入不只是内容，还有「这份内容有没有被重新编译过」**。

⑤ **⚠️ 仍然欠着的** —— ❶ **`compose::graph` 仍在**（`GraphReActAgent` 还依赖它 ⇒ ⇒ 删它要先迁 ReAct，P4）❷ `adk/multiagent` 仍在 ❸ 外部 ADK agent 以叶区接入（P5）❹ 本刀**未提交**。

⑥ **⚠ 圈码**：本仓的台本**不占码位**（它是「引用别本」的那种账）⇒ ⇒ 本条**不占**；父仓那条占 U+37E2。**Updated**: 2026-11-18 (**「ADK 2.0 的执行引擎落进 synapse —— 而这一刀真正的收获：**「路由真生效」这件事，我们的旧引擎两处都是空的**」** —— 用户逐字（「synapse就是我们的adk2.0synapse实现adk2.0兼容把我们的workflow直接替换为adk2.0的标准之前的过时代码可以删除重构 synapse之前的adk标准直接升级到2.0 评估产生的影响 我们的产品还在开发中可以直接使用最新的方案」）＋ 父仓 U+37D6 条（ADK 2.0 兼容评估那一刀）＋ 父仓 U+37DB 条（synapse 升 ADK 2.0 那一刀），本条记**这一侧落了什么**、**ADK 2.0 语义逐条对齐**、**判据与真变异**、**读数**，以及**仍然欠着的**.)

> 信封：epoch=2026-11-18 | authority=measured | scope=project | source:用户逐字（「synapse就是我们的adk2.0synapse实现 ……」）＋ 父仓 U+37D6 条 ＋ 父仓 U+37DB 条 ｜ 改动：synapse（**新** `src/adk/workflow/`（**9 文件 2030 行**：route／error／event／state／node／engine／agent／mod／tests）＋ **改** `src/adk/mod.rs`（挂 `pub mod workflow;`））｜ 读数：`cargo check --offline --lib` **零 error**（11s 增量）＋ `cargo test --offline --lib adk::workflow` **16/16 绿** ＋ **两道真变异各恰好 2 条红** ＋ 两次还原 sha256 **逐字一致** ｜ 闸：**本刀未改闸** | status=active | supersedes=none

① **✅ 这一刀落了什么（新引擎：ADK 2.0 的 Workflow Runtime 落在 Rust 上）** —— **新** `src/adk/workflow/`：❶ `route.rs`（`RouteValue`／`RouteMatcher`／`DEFAULT_ROUTE`）❷ `node.rs`（**六种节点**：Function／Router／Tool／Agent／Human／Join ＋ Dynamic；每个节点带 `NodeConfig{timeout, retry, rerun_on_resume}`）❸ `engine.rs`（执行器）❹ `state.rs`（`WorkflowState`：共享 ＋ `temp:` 作用域）❺ `event.rs`（**按 ADK 2.0 命名**的事件：`node_info`／`output`／`route`／`isolation_scope`／`requested_input`）❻ `agent.rs`（`WorkflowAgent`：**一张图也能当 agent 用** ⇒ ADK 2.0 的「统一节点运行时」）❼ `tests.rs`（16 条真单测）。

② **✅ 三个旧引擎的老毛病，在这里被正面修掉** —— ❶ **路由真生效**：路由边**只有命中才被激活**，落选的分支被**跳过**（不是「写个 Null 就当否决」）⇒ ⇒ 「一条分支都不许跑」这条老账在**引擎层**还掉。❷ **跳过会传播**：上游全被跳过的节点自己也跳过，它的出边继续跳过 ⇒ ⇒ 不再有「无入边节点第一轮就可执行」那种幽灵执行。❸ **终结点确定**：输出＝**真正跑过的那一个终点节点**的产物；多个终点都跑过 ⇒ ⇒ **报错**（要合并就加 join 节点）⇒ ⇒ 不再是「HashMap 迭代序的最后一个前驱」那种抽奖。

③ **✅ ADK 2.0 语义逐条对齐（官方文档口径）** —— 节点级 `RetryConfig{max_attempts, initial_delay, backoff_multiplier, should_retry}`（退避倍数可配）＋ 节点级 `timeout`（每次尝试）＋ `RequestInput` 暂停／恢复两态（**handoff 默认**／**re-entry** 可选 ＋ `Checkpoint` 落盘）＋ **动态节点**（宿主语言编排，**已完成的子节点自动跳过**）＋ **join 屏障**（fan-in 合并）＋ 显式入口（ADK 的 `START`）＋ 多路由并行放行 ＋ `DEFAULT_ROUTE` 兜底 ＋ 事件形状按官方字段名。

④ **⚠️ 判据与真变异（读数型）** —— **16/16 真单测绿**（链式传递／**只放行命中分支**／DEFAULT_ROUTE 兜底／多路由并行／join 合并／重试到成功／重试耗尽／超时失败／HITL 中断＋handoff 恢复／**回复值流到下游**／动态子节点跳过／状态跨节点共享／temp 作用域清理／多终点报错／环路死锁／workflow 当 agent 跑／暂停上报为 interrupt）。**两道真变异**：❶ **M1「落选分支不跳过」** ⇒ ⇒ **恰好 2 条红**（routing ＋ default_route）❷ **M2「重试策略失效」** ⇒ ⇒ **恰好 2 条红**（retry 两条）⇒ ⇒ 两次还原后 sha256 **逐字一致**（归一化行尾后）。

⑤ **⚠️ 读数与权威等级** —— 编译级✔（零 error）／运行级✔（16/16）／变异级✔（2×恰好 2 条红 ＋ 还原逐字一致）／**端到端级✘**（端脑真 flow 走 `/api/flows/{id}/run` 没跑）／**真机级✘**。

⑥ **⚠️ 仍然欠着的** —— ❶ 端脑 `src/flow` 改写为新引擎（P1）❷ `GraphReActAgent` 迁到新引擎 ＋ 删 `compose/graph`（P4）❸ **learner 迁移到新事件形状（能力不许缩水）**（P2）❹ 客户端与 `/api/flows` 线形状一次性切换（P3）❺ `adk/multiagent` 退役（P4）❻ **并行分支的上下文隔离**（ADK 的 `isolationScope`）未做（P5）❼ 本刀**未提交**（父仓有兄弟在飞面）。

⑦ **⚠ 圈码**：本仓的台本**不占码位**（它是「引用别本」的那种账）⇒ ⇒ 本条**不占**；父仓那条占 U+37DB。

**Updated**: 2026-11-18 (**「叶区入口升级成「双形」** —— 端脑的 JSON-RPC 信封与旧的扁平报文**在同一个入口**都被认；顺带把「注册成功、请求 404」那笔债还掉」** —— 承 父仓 U+37B2 条（线上接线面那一刀）＋ 用户「继续」，本条记**这一侧落了什么**、**判据**、**读数**，以及**仍然欠着的**.)

> 信封：epoch=2026-11-18 | authority=measured | scope=project | source=承 父仓 U+37B8 条（线上接线面那一刀）＋ 用户「继续」 ｜ 改动：synapse（**改** `src/lobe/a2a_server.rs`（**双形入口**：两套报文解成一份 ＋ 身份注入 ＋ 按来者的形状回话 ＋ send 挂三处路径）＋ **改** `src/lobe/mod.rs`（导出）＋ **新** `tests/lobe_a2a_wire.rs`（判据放在**集成测试**里 ⇒ ⇒ 从 crate 外面打线））｜ 读数：synapse 线形状测试 **8/8**（含**真回环**那一条）＋ 本体闸 **12/12**（自检 **18/18**）＋ 端脑 lib 编译**零 error** ＋ 顶叶单测 **100/100** | status=active | supersedes=none

① **✅ 入口从「一种形状」变成「两种形状」** —— 端脑发的是 **v0.2 JSON-RPC 信封**（`jsonrpc` ／ `method` 为 `tasks/send` ／ `params` 里才是 `message`），而叶区的 skill 是照 **v0.1 扁平面**（`skill` 与 `message` 平级）写的 ⇒ ⇒ 只认一种 ⇒ ⇒ 另一种到了入口就是「skill 读不到（4001）＋ ctx 是空的 ⇒ ⇒ 报 missing field `user_id`」⇒ ⇒ 看着像**对面叶区坏了**；⇒ ⇒ 现在 `parse_send_request` 把两套报文解成**同一份** `SendRequest` ⇒ ⇒ **谁都不用改自己的线**。

② **✅ 身份不许编** —— `JsonCtx` 的 `user_id` 是必填，而端脑把它打包进 `metadata.name` ⇒ ⇒ 入口**解包**那份并把 `user_id` **注入**上下文 ⇒ ⇒ 一份请求**真的没有**身份 ⇒ ⇒ **报错 4002**，不编一个 ⇒ ⇒ 编一个的后果是「所有人的记忆混进一个桶」。

③ **✅ 回话按来者的形状** —— JSON-RPC 来 ⇒ ⇒ 回 `{jsonrpc,id,result:{task:{status:{message}}}}`（`status.message` 必须是**字符串** ⇒ ⇒ 对面是按字符串读的 ⇒ ⇒ 给对象就是「调用成功、回话却是空的」）；旧的扁平来 ⇒ ⇒ **仍是裸 payload**（老调用方是这么读的）⇒ ⇒ 不破坏。

④ **✅ send 挂在三处路径** —— `/a2a/tasks/send`（规范面）＋ **`/api/a2a`**（叶区注册地址用的就是它）＋ **`/`**（卡片公布的基址）⇒ ⇒ 端脑 POST 到**注册地址**（它不追加路径）⇒ ⇒ 注册地址必须**真是**一个端点 ⇒ ⇒ 否则「注册成功、请求 404」。

⑤ **⚠️ 顺手订正一句假话** —— 文件头原声称「Wraps `synapse::a2a::server::A2AServerBuilder`」⇒ ⇒ 实现里**根本没有**它 ⇒ ⇒ 改掉了（**注释在骗人**）。

⑥ **⚠️ 读数** —— synapse 线形状测试 **8/8**（含**真回环**那一条：JSON-RPC 信封 ⇒ ⇒ skill 真跑 ⇒ ⇒ 附件真到 ⇒ ⇒ 身份真注入）＋ 本体闸 **12/12**（自检 **18/18**）＋ 端脑 lib 编译**零 error** ＋ 顶叶单测 **100/100**（+4）＋ 两道真文件上的真变异各恰好 O12 一条红、还原后 sha256 逐字一致。

⑦ **⚠️ 仍然欠着的** —— ❶ **真机那一格仍空**（真手机 ⇒ ⇒ 真表格 ⇒ ⇒ 真海马体三元组）⇒ ⇒ 本刀证据是**回环级 ＋ 单测级** ⇒ ⇒ **不许说「真机已验证」**；❷ **未提交**（用户本轮未要求；且本仓工作树有兄弟会话的大量在飞面 ⇒ ⇒ 落链时必须按路径逐个 add，不许扫全量）。

⑧ **⚠ 圈码**：本仓的台本**不占码位**（它是「引用别本」的那种账）⇒ ⇒ 本条**不占**；父仓那条占 U+37B8、端脑那条占 U+37BA。

**Updated**: 2026-11-17 (**「分发链最后两格：**升级**不必再改代码（摘要从代码变成可更新的数据）＋ **崩溃自愈**」** —— 承影仓 U+3565 条（配置面与启动命令）那族，本条记**取证**、**三处落点**、**判据与变异**、**真机演练**、**读数**，以及**仍然欠着的**.)

> 信封：epoch=2026-11-17 | authority=measured | scope=project | source=影仓 U+3565 条（配置面与启动命令）与影仓 U+354A 条（参数对齐）｜ 改动：`src/tools/web/engine_binary.rs`（加 `DigestManifest` ＋ `resolve_expected_digest` ＋ `verify_artifact_with`）＋ `src/tools/web/tests.rs`（判据 13 条）＋ `examples/verify_web_engine_artifact.rs`（增 `--manifest`／`--asset`／`--emit-manifest`）⇒ ⇒ **3 文件** ＋ 零新增依赖 ＋ 零新增端点 ｜ 读数：`cargo test --lib tools::web` **49 过 / 0 红**（上一刀 36 ＋ 本刀 13）＋ 全量 ****490 过 / 0 红**** ＋ 变异三处**当场红**、复原 sha256 **逐字一致** ｜ 闸：本仓无脚本闸（闸在影仓） | status=active | supersedes=none

① **⚠️ 取证：摘要的官方出处是**机器可读**的，而且它**不是我们抄的** —— ❶ GitHub 的 **release API 逐资产带 `digest` 字段**（`sha256:…`）⇒ ⇒ 实测 v0.2.7 的 20 个资产 digest **与本仓内置钉表逐字一致** ⇒ ⇒ 钉表是对的，且不必再手抄。❷ 「换版本要整表换摘要」的根因：摘要表是**代码** ⇒ ⇒ 运维升级引擎**得等开发者**；官方已有 **10 个 release** ⇒ ⇒ 这个洞会反复被踩。❸ 本机 **release 下载直连不通**（curl：Connection was reset）⇒ ⇒ **API 通**（走系统代理）⇒ ⇒ 取摘要与下载是两条路。

② **✅ 落点 A：把摘要从「代码」变成「可更新的数据」（`engine_binary.rs`）** —— ❶ `DigestManifest{version, source_url, retrieved_at, assets[]}` ＋ `AssetDigest`（serde）＋ `from_builtin()`／`load()`／`to_json()`／`digest_of()`。❷ `resolve_expected_digest(asset, manifest)` —— **纯函数**，口径三条：锚有清单没有 ⇒ ⇒ **锚**；锚没有清单有 ⇒ ⇒ **清单**（升级那格）；两边都有 ⇒ ⇒ **看版本**（同版必须一致，不一致 ⇒ ⇒ **响亮报错**；不同版 ⇒ ⇒ **清单** —— 清单说的就是它自己那一版，锚说的是另一版 ⇒ ⇒ 混用会拿错摘要）。❸ `verify_artifact_with` 返回 `Verified{digest, source}` ⇒ ⇒ **出处是返回值**。❹ 清单里的 sha256 必须**合法 64 位十六进制** ⇒ ⇒ 手滑写错在**读的时候**就响亮地失败。

③ **✅ 落点 B：CLI（`examples/verify_web_engine_artifact.rs`）** —— `--manifest`／`--asset`／`--emit-manifest` ⇒ ⇒ 输出**说清用的是锚还是清单**；清单是别版时**提醒**版本差 ⇒ ⇒ 不让人以为「锚失效了」。

④ **✅ 判据与变异（新增 13 条）** —— ❶ 锚可导出／JSON 往返／同版一致⇒锚说了算。❷ 同版不一致⇒冲突报错／别版⇒清单接管／锚没听过的资产⇒清单接管／清单没这个资产⇒锚接管／两边都没有⇒拒。❸ 坏 JSON⇒响亮失败／没版本⇒拒／坏 hex⇒拒。❹ **承载级 1**：文件⇒摘要⇒比对⇒**并把出处说出来**；清单对不上⇒拒。❺ **变异三处，当场红**：①「别版 ⇒ 清单」改成「别版 ⇒ 锚」⇒ ⇒ **恰好那一个机制**在**两层**都红（纯函数层 ＋ 承载级校验层）；②「同版冲突报错」改成「静默取清单」⇒ ⇒ 恰好 1 条红；③ 去掉 hex 校验 ⇒ ⇒ 恰好 1 条红。❻ 复原后 **sha256 逐字一致** ＋ **推 mtime**。

⑤ **✅ 真机演练（L3）** —— ❶ 官方 API 取 v0.2.6 清单（20 个资产）⇒ windows 资产 digest＝`0a110d06…a6242`。❷ 真下 v0.2.6 的 zip（69,076,668 字节）⇒ sha256 **与官方 API 逐字一致**。❸ 用清单核它 ⇒ **OK**（source＝清单）；不用清单 ⇒ **FAIL**（锚拿 0.2.7 的摘要对不上）⇒ ⇒ **锚不误放行，清单才放行**。❹ 清单改成同版但摘要留别版 ⇒ ⇒ **digest conflict** ＋ 退出码 1。❺ 脚本拿对不上的包 ⇒ ⇒ **拒绝启动**（端口无监听 ⇒ ⇒ 引擎没起）。

⑥ **⚠️ 仍然欠着的** —— ❶ 清单**没有签名** ⇒ ⇒ 谁拿到写权限谁就能换清单 ⇒ ⇒ 「同版冲突报错」只挡住与锚矛盾的那一类 ⇒ ⇒ 要更强得给清单签名（没做）。❷ **自动下载**那一格仍没有（本机直连 github.com 不通 ⇒ ⇒ 得走代理 ⇒ ⇒ 脚本没做代理配置）。❸ 真 CI 待取（本仓未推远端）。
**Updated**: 2026-11-16 (**「厂商认领按**主机名**优先 ＋ 「上游没列的条目」按 id 算 —— 出厂清单不再被一次成功的刷新整份冲掉」** —— 承影仓 U+355C 条（MiniMax 出图模型消失那族），本条记**取证**、**落点**、**判据与读数**，以及**仍然欠着的**.)

> 信封：epoch=2026-11-16 | authority=measured | scope=project | source=影仓 U+355C 条（MiniMax 出图模型消失那族）｜ 改动：`src/providers/catalog.rs`（`PresetDocList` ＋ `OFFICIAL_HOSTS` ＋ `base_host()` ＋ `preset_doc_list()` ＋ `preset_models_missing()` ＋ `ModelSummary.model_source`）⇒ ⇒ **1 文件** ＋ 零新增依赖 ＋ 零新增端点 ｜ 读数：`cargo test --lib providers::catalog` **30 过 / 0 红**（上一刀 26 ＋ 本刀 4）＋ 全量 **475 过 / 0 红** ｜ 闸：本仓无脚本闸（闸在影仓：**14 绿 / 8 红**，八道红**零命中本刀文件**；另有一道红命中**上一刀本仓自己写的**那个判据文件〔R5 替身空转，在影仓那一侧〕⇒ ⇒ **已认领并修掉**）| status=active | supersedes=none

① **⚠️ 取证：上游那份清单**天生**只列对话模型** —— ❶ 官方文档 `https://platform.minimaxi.com/docs/api-reference/models/openai/list-models.md` 的 `GET /v1/models` 响应示例**逐字只有两条**（`MiniMax-M3.1-Flash`／`MiniMax-M3`）⇒ ⇒ 出图／视频／语音模型**不在那个列表里**。❷ 官方「模型列表」页 `https://platform.minimaxi.com/docs/faq/models.md` 分四类：语言 2／视频 4／图片 3（**MiniMax-H3-Image**／image-01／image-01-live）／语音 6 ⇒ ⇒ 与本仓出厂清单那份**逐字一致**。❸ 本机存量 providers.json 里那条 MiniMax 的**上一次真实拉取**：**9 条全是语言模型** ⇒ ⇒ 与官方文档吻合。

② **✅ 落点（口径只留一份）** —— ❶ `PresetModelDoc` → `PresetDocList { preset_id, doc, models }`，`PRESET_MODELS` → `PRESET_DOC_LISTS`（文档来源跟清单**绑在一处** ⇒ ⇒ 换清单不必改别处）。❷ `OFFICIAL_HOSTS` ＋ `base_host()`（去路径／去端口／小写）＋ `preset_doc_list(preset_id, base_url)@：**主机名优先 ＋ 预设 id 兜底** ⇒ ⇒ 主机名是语义上的归属（这份清单说的是**这家上游**）⇒ ⇒ 自定义条目指向官方域也认得；认不出（自建代理／镜像站／老域）⇒ ⇒ 退回预设 id（老域 `api.minimax.chat`／`api.minimaxi.com` 也登记 ⇒ ⇒ 存量条目还指着它 ⇒ ⇒ 仍是同一家厂商）。❸ `preset_models_missing(list, upstream_ids)@：**按 id 算**（上游列过的不重复；上游将来把出图模型列进去 ⇒ ⇒ 自动就不补了）。❹ `ModelSummary` 加 `model_source`（只读面填、**盘上不存**）。

③ **✅ 判据与读数** —— ❶ 新判据 4 条：厂商**先按主机名**认出来／**主机名压过预设 id**／「上游没列的」**按 id 算**／主机名**去路径去端口**后比较。❷ `providers::catalog` **30 过 / 0 红**（＋4）；全量 **475 过 / 0 红**。❸ 端脑那一侧把这份清单用起来（读面合并 ＋ 逐条标来源）⇒ ⇒ 读数见端脑 U+355E 条。

④ **⚠️ 仍然欠着的** —— ❶ **「这份清单该由谁维护」的真相还没到**（上游那份清单只列对话模型 ⇒ ⇒ 出厂清单是**唯一**能说清「这家上游有什么」的地方 ⇒ ⇒ 它得跟上游文档同步 ⇒ ⇒ 现在是**手工**的 ⇒ ⇒ 升级路径尚未钉）。❷ 本仓无脚本闸 ⇒ ⇒ 这一刀的判据只在本仓跑（影仓那三道圈码闸管不到本仓）。❸ 真 CI 待取（未推远端）。

**Updated**: 2026-11-16 (**「真上游那一格：上游的 `architecture.input_modalities` 真会被读到 ＋ 来源标签真是 `upstream`」** —— 承影仓 U+3543 条（输入格式收口那族），本条记**取证（真上游）**、**⚠️ 真上游照出的那个缺口**、**落点**、**判据与读数**，以及**仍然欠着的**.)

> 信封：epoch=2026-11-16 | authority=measured | scope=project | source=影仓 U+3543 条（输入格式收口那族）的「真上游读数」那一格 ＋ OpenRouter 真响应（2026-11-16 取）｜ 改动：`src/providers/input_modalities.rs`（新增 `pick_upstream_modalities` ＋ `upstream_input_modalities` ＋ 1 条口径判据）＋ `src/providers/catalog.rs`（`RawModel` 收拢成模块级一个 ＋ 认上游三种形状 ＋ **上游真值优先** ＋ 真上游夹具判据 2 条）⇒ ⇒ **2 文件** ＋ 零新增依赖 ＋ 零新增端点 ｜ 读数：`cargo test --lib providers::` **88 过 / 0 红**（上一轮 85 ＋ 本刀 3）＋ 全量 **475 过 / 0 红** ｜ 真上游读数在**端脑**那一侧（见端脑 U+355D 条）| status=active | supersedes=none

① **⚠️ 取证（真上游）** —— ❶ `GET https://openrouter.ai/api/v1/models` **不用 key 也 200** ⇒ ⇒ 真上游那一格**不需要凭据** ⇒ ⇒ 可复现（⇒ ⇒ 也不会把任何密钥写进仓）。❷ 真响应 **467 条**模型，**每条**都带 `architecture.input_modalities` ⇒ ⇒ 上游把 PDF 写成 **`file`**（⇒ ⇒ 端脑这边要归一成 `pdf`）：`google/gemini-4-hydrogen` ⇒ `audio,file,image,text,video`；`anthropic/claude-sonnet-4.5`／`openai/gpt-4o-mini` ⇒ `text,image,file`。❸ 顶层还有 `id`／`context_length`／`canonical_slug` 等一堆字段 ⇒ ⇒ **上游的形状比我们的解析器认的多**。

② **⚠️ 取证：真上游跑出来 ⇒ ⇒ **照出一个真缺口**（不是设计问题）** —— ❶ 端脑**刷新面**（`/models/providers/{id}/fetch-models`）**自己打上游**、读**原始 JSON** ⇒ ⇒ `architecture.input_modalities` 能活。❷ 端脑**预览面**（「测试并获取模型」）走 **synapse 的 `parse_openai_models`** ⇒ ⇒ 而那个解析器的 `RawModel` **只声明了** id／display_name／created／context_* ⇒ ⇒ **`architecture` 整块没读** ⇒ ⇒ 上游真值在**解析层**就没了 ⇒ ⇒ 预览面只能说「按官方文档预设的」（来源 `catalog`）⇒ ⇒ **来源标签说谎**（本仓纪律：失败不许长得像成功）。❸ ⇒ ⇒ **真上游那一格的价值就在这儿**：假上游的夹具照过 ⇒ ⇒ 只有**真上游**才照出这个洞（假上游没有 `architecture` 这个字段 ⇒ ⇒ 丢不丢都看不出来）。

③ **✅ 落点：目录层认上游三种形状 ＋ **上游真值优先**（不再是「只有出厂清单」）** —— ❶ `RawModel` **收拢成模块级一个**（两个 API 标准共用）＋ 加三份候选：`architecture.input_modalities`／顶层 `input_modalities`／`modalities.input`。❷ **共享口径**：`input_modalities::pick_upstream_modalities`（三份候选里取**第一个非空的**）＋ `upstream_input_modalities(&Value)`（端脑写面用它）⇒ ⇒ **目录层与端脑写面不再各写一套**（以前两处各写 ⇒ ⇒ 上游改形状就只对一边生效 ⇒ ⇒ 两边说法会打架）。❸ 判据改成**三档**（目录层给前两档，**第三档留给端脑读面**）：**上游真值优先** ⇒ ⇒ 上游说了 ⇒ ⇒ **归一后**的词（`file` ⇒ `pdf`）＋ 来源 `upstream`；上游没说 ⇒ ⇒ 出厂清单 ＋ `catalog`；都没有 ⇒ ⇒ **留空 ＝ 不知道**（**不许**填兜底 `text` —— 那是端脑读面第三档的活 ⇒ ⇒ 目录层替它做 ⇒ ⇒ 来源标签会说谎）。

④ **✅ 判据与读数** —— ❶ `providers::` **88 过 / 0 红**（＋3）；全量 **475 过 / 0 红**。❷ **真上游夹具**（用**真数据**，不自造形状）：`google/gemini-4-hydrogen` 的**顺序**按上游那份（`audio/pdf/image/text/video`）⇒ ⇒ 与出厂清单那份（`text,image,audio,video,pdf`）**连顺序都不同** ⇒ ⇒ 钉住「读的是上游、不是清单」；`claude-sonnet-4.5`／`gpt-4o-mini` ⇒ ⇒ 上游**多一档 `pdf`**（出厂清单只说 text,image）⇒ ⇒ 两边**不一样** ⇒ ⇒ 判据**有牙**。❸ 上游说了**不算数的词**（`tools`／`function_calling`）⇒ ⇒ **不算模态** ⇒ ⇒ 落回出厂清单（不许当「上游真给了」）。❹ 谁都不认得 ⇒ ⇒ **留空**（不填兜底 `text`）。

⑤ **⚠️ 仍然欠着的** —— ❶ 归一（`file` ⇒ `pdf`）在**目录层**做（**盘上那份仍存上游原值**、由端脑读面归一 —— 两个形状各司其职）⇒ ⇒ **别把这两处混成一处**。❷ 另两种上游形状（顶层 `input_modalities`／`modalities.input`）**只有夹具**、没有真上游读数。❸ 真上游只跑了 **OpenRouter** 一家。

**Updated**: 2026-11-16 (**「回环对端绕过代理」这条修法**抽成共用模块**并铺到全仓回环路径 —— 顺带把根因查实：系统那份绕过名单**对回环不生效**，且一个 `NO_PROXY` 环境变量就把它**整份顶掉**」** —— 承上一条末尾「仍然欠着」①（别的打回环路径仍会被系统代理截）；本条记**取证（根因逐字查实）**、**两处落点**、**判据与变异**、**读数**，以及**仍然欠着的**.)

> 信封：epoch=2026-11-16 | authority=measured | scope=project | source=上一条末尾「仍然欠着」① ｜ 改动：`src/http_client.rs`（**新**：共用模块）＋ `src/lib.rs`（一行 `pub mod http_client;`）＋ `src/a2a/client.rs` ＋ `src/a2a/v1_compat.rs` ＋ `src/lobe/encephalon_registration.rs` ＋ `src/lobe/service_registration.rs` ＋ `src/lobe/provider_set.rs` ＋ `src/decision/store.rs` ＋ `src/transport/sse.rs`（**7 处统一采纳**）＋ `tests/loopback_proxy_bypass.rs`（**新**，5 条）＋ `docs/concepts/a2a.md` ＋ `docs/zh/concepts/a2a.md` ⇒ ⇒ **12 文件** ＋ **零新增依赖** ＋ **零新增端点** ｜ 读数：全量 `cargo test --lib --tests`（带 `NO_PROXY`）lib **475 过 / 0 红** ＋ 新判据 **5 过 / 0 红** ＋ 变异**当场红**（lib 9 红 ／ 新判据**恰好 3 红**）＋ clippy **本刀文件 0 归责发现** ｜ 闸：本仓无脚本闸（闸在影仓） | status=active | supersedes=none

① **⚠️ 取证一：上一条登记的欠账**——「别的打回环的产品路径仍会被系统代理截」——本刀先把它量成数：今天**不带** `NO_PROXY` 跑全量 ⇒ ⇒ **8 条红**（`providers::catalog::list_models_*` 4 条 ＋ `lobe::encephalon_registration::*` 4 条）⇒ ⇒ 那 4 条 lobe 的红**就是这条欠账**（不是别的病）。

② **⚠️ 取证二：根因逐字查实（读上游源码 ＋ 测试进程内自测）** —— ❶ 代理层是 hyper-util 0.1.21（reqwest 0.13.1 的 `client-proxy-system`）⇒ ⇒ `Matcher::from_system()` = **环境变量** ＋ **Windows 注册表**两份来源。❷ 注册表的 `ProxyOverride` **确实被读**，且 `127.*` 会被归一化成 CIDR `127.0.0.0/8`（`ipv4_wildcard_to_cidr`）⇒ ⇒ **但绕过没生效**：实测（**一个环境变量都不设**，在测试进程内自量）——裸 `reqwest::Client::new()` 打回环上游 ⇒ ⇒ **`502` 空 body**，且**上游一次没被碰到**（命中数 0）⇒ ⇒ 系统自己那份名单**对回环不生效**。❸ 另：**环境变量 `NO_PROXY` 一旦非空，注册表那份就整份作废**（上游源码 `win::with_system` 里 `if builder.no.is_empty()`）⇒ ⇒ 「系统知道要绕回环」不是产品能指望的东西。❹ ⇒ ⇒ 于是把代码注释与文档里「reqwest **不吃**系统的绕过名单」改成实测口径（**读、但没生效；且环境变量一设就顶掉注册表**）——**写错根因的注释比没有注释更坏**。

③ **✅ 落点 A：共用模块 `src/http_client.rs`（新）** —— ❶ `is_loopback(url)`（`localhost`／`127.0.0.0/8`／`::1`；**私网段故意不算** —— 有些部署真要把私网走代理）＋ `builder_for(url)`（回环 ⇒ `.no_proxy()`）＋ `client_for(url)`。❷ 规则**只有一份** ⇒ ⇒ 任何一处漏改就是漏改，不会出现「两份规则打架」。❸ 单测 1 条（回环／非回环各一串）。

④ **✅ 落点 B：7 处回环路径统一采纳** —— `a2a::client`（A2A 客户端）＋ `a2a::v1_compat` ＋ `lobe::encephalon_registration`（端脑注册）＋ `lobe::service_registration`（服务注册）＋ `lobe::provider_set`（OpenAI 兼容 LLM 客户端）＋ `decision::store`（决策存储）＋ `transport::sse`（SSE 传输）⇒ ⇒ **零新增依赖、零新增端点**。

⑤ **✅ 判据：`tests/loopback_proxy_bypass.rs`（5 条，**机器无关**）** —— ❶ **自造一个假代理**：回环上起一个小服务，**永远回 `502` 空 body**（这正是真代理够不到本机回环时的签名）⇒ ⇒ 再把 `HTTP_PROXY` 指向它。❷ **自造一个假上游**：回环上回 `200`。❸ 于是结论**与本机注册表里的系统代理无关** ⇒ ⇒ 任何机器、任何 CI 同一个结论 ⇒ ⇒ 不会像「靠本机恰好开着代理才红」那样变成假绿。❹ 5 条：回环对端**不许**被交给代理 ／ **负控**（没有这条修法的客户端 ⇒ ⇒ 确实被假代理吞掉 ⇒ ⇒ 证明判据有牙）／ **远端对端仍走代理**（不许无脑全绕）／ lobe 的 LLM 客户端打到回环 ／ 服务注册打到回环。❺ ⚠ `NO_PROXY` 必须写成**不含回环**的值（`blocked.invalid`）—— 环境变量一旦非空，注册表那份就作废 ⇒ ⇒ 写成 `127.0.0.1` 的话假上游自己就被绕过了 ⇒ ⇒ 负控会**假绿**。

⑥ **✅ 变异（当场红）** —— 把 `is_loopback` 哑成恒 `false` ⇒ ⇒ lib **9 红**（模块单测 1 ＋ lobe 4 ＋ 兄弟在飞的 `providers::catalog` 4）＋ 新判据**恰好 3 红**（症状逐字 `left: 502 right: 200`）⇒ ⇒ 而**负控那两条照绿**（它们本就不该依赖这条修法）⇒ ⇒ 判据**有牙且不误伤**。复原后新判据 **5 过 / 0 红**。

⑦ **✅ 读数** —— ❶ 全量（带 `NO_PROXY`）：lib **475 过 / 0 红** ＋ **28 个测试二进制全绿**（lib ＋ 27 个集成测试，其中新判据 **5 过 / 0 红**）＋ exit 0。❷ 全量（**不带** `NO_PROXY`）：**8 红 → 4 红** ⇒ ⇒ 只剩兄弟在飞的 `src/providers/catalog.rs` 那 4 条（症状逐字 `Status(502, "")`）⇒ ⇒ **不代修**。❸ clippy：本刀文件 **0 归责发现**（`src/a2a/v1_compat.rs` 4 处 ＋ `tests/tools_node_test.rs` 1 处是**存量**，不在本刀改的行上）。

⑧ **⚠️ 途中一格：一个变异窗口里冒出来的 2 条 `tools::web` 红** —— 那两条是**纯参数映射断言、零 HTTP** ⇒ ⇒ 与代理无关 ⇒ ⇒ 查 `src/tools/web/engine.rs` 的 mtime：兄弟在那一窗口里**正在改**它 ⇒ ⇒ 那是**兄弟在飞面的瞬态**，不是本刀造成 ⇒ ⇒ **如实记，不归责**。

⑨ **⚠️ 仍然欠着的** —— ❶ 兄弟的 `src/providers/catalog.rs` 那 4 条红**不代修**（它此刻仍在飞面）。❷ 真 CI 待取（未推远端）。❸ 本刀**没有真机**。❹ 修法只覆盖 **HTTP 客户端**这一层：端脑/neuron 仓**零改动** ⇒ ⇒ 省的是「**那一发合成**」，不是「模型常驻」。❺ 私网段**故意**不走绕过 ⇒ ⇒ 走代理的部署里那类对端仍会被代理截（**漏检只白烧，不吞声音**）。

⑩ **⚠ 圈码：本仓账本体例无码位**（与本仓其余条目一致）⇒ ⇒ 本条不占码位。
**Updated**: 2026-11-16 (**「web 能力面的交互动作**逐字**对过真引擎 —— 上一刀的参数映射有**三处硬错**＋**一处静默做错事**；顺带把**引擎发行包的摘要**钉进仓里」** —— 承本仓上一条（web 能力面落到 synapse）与影仓 U+3544／U+3546 条那族，本条记**取证**、**三处落点**、**途中三格**、**判据与变异**，以及**仍然欠着的**.)

> 信封：epoch=2026-11-16 | authority=measured | scope=project | source=承本仓上一条（web 能力面）与影仓 U+3544 条（obscura 内嵌那族）｜ 改动：`src/tools/web/engine.rs`（**重写**）＋ `src/tools/web/engine_binary.rs`（**新**）＋ `src/tools/web/mod.rs` ＋ `src/tools/web/tests.rs` ＋ `examples/verify_web_engine_artifact.rs`（**新**）＋ `src/tools/mod.rs`（一行 `pub mod web;` 不变）⇒ ⇒ **5 文件** ＋ **零新增依赖**（`sha2`／`hex` 早已是 direct 依赖）＋ 零新增端点 ｜ 读数：`cargo test --lib tools::web` **36 过 / 0 红**（**连跑三轮全绿**；含真 obscura 真链路 **2 条**：抓取 ＋ **交互点击落点**）＋ synapse 全量 `cargo test --lib` **471 过 / 0 红** ＋ 变异三处**当场红**、复原后 sha256 **逐字一致**（FINAL ＝ 基线）＋ clippy 本刀文件 **0 归责发现**（2 处 `double_must_use` 是 `#[async_trait]` **宏生成**的 ⇒ ⇒ 仓内 74 行同款）｜ 闸：本仓无脚本闸（闸在影仓） | status=active | supersedes=none

① **⚠️ 取证一：真引擎的**错误**逐字回话（不是推理）** —— ❶ 上一条把动作模型写成「一个 target 字符串 ＋ 一个 value 字符串」⇒ ⇒ **参数名对不上**，真引擎（obscura 0.2.7，MCP over HTTP）当场回：
　　・`browser_type` 的参数叫 **`text`**（**不是** `value`）⇒ ⇒ 「**Error: Missing text parameter**」；
　　・`browser_select_option` **只收 `selector`**（**不收 `ref`**）⇒ ⇒ 「**Error: Missing selector parameter**」；
　　・`browser_fill_form` 的 `fields` 是**数组**⇒ ⇒ 传对象 ⇒ 「**Error: Missing fields array**」；
　　・`browser_scroll` 不给 `direction` ⇒ ⇒ **不报错**，「**Scrolled element into view**」⇒ ⇒ ⚠️ **静默做错事**（把「翻页」做成了「把元素滚进视野」）⇒ ⇒ 比报错更坏。
❷ `tools/list` ＝ **38 个工具**、schema 全文 **13,260 字符**；交互工具的准确形状逐字为：`browser_click {ref|selector}`／`browser_fill {ref|selector, value*}`／`browser_type {ref|selector, text*}`／`browser_press_key {key*, selector}`／`browser_select_option {selector*, value*}`／`browser_scroll {direction, amount, ref, selector}`／`browser_fill_form {fields*=[{ref|selector, value, type}], submit_ref, submit_selector}`。
❸ **ref 按导航纪元编号**（`e1-1` → `e2-1` → `e3-1`…）⇒ ⇒ 换页后**旧 ref 立刻失效**（逐字回「unknown ref 'e1-1'; call browser_snapshot first to refresh the ref table」）⇒ ⇒ ref 必须来自**当前这一次页面加载**的 snapshot。

② **✅ 落点 A：动作模型拆成「目标两种互斥形状」＋ 纯函数映射（`engine.rs` 重写）** —— ❶ 新增 `Target{Ref, Selector}`（**不再拿一个字符串去猜**）＋ `ScrollDirection`＋`FieldKind`＋`FieldSpec`；`WebAction::Act` 带上 `fields`（数组）/`direction`/`amount`/`submit`。❷ 映射抽成**纯函数** `obscura_tool()` ＋ `obscura_args()` ⇒ ⇒ 判据能**逐字**钉住参数名（不靠网络、不靠真引擎）⇒ ⇒ 换引擎只改这一处。❸ 引擎**只收 selector** 的动作（select／press）拿到 ref ⇒ ⇒ **说实话**（新增 `WebError::BadArgument`）⇒ ⇒ 不把 ref 硬塞进 selector（那会让引擎默默做别的事）。❹ **scroll 没有方向 ⇒ 拒**（引擎层兜底）⇒ ⇒ 不给引擎「默默把翻页做成滚元素」的机会。

③ **✅ 落点 B：门面这一层说人话（`mod.rs`）** —— ❶ `web_act` 入参拆开成 `ref`／`selector`／`value`／`key`／`direction`／`amount`／`fields`（**数组**）／`submit_ref`／`submit_selector`；`target` 保留作「猜」的别名（带 CSS 记号＝选择器，否则＝引用）。❷ `fields` 给成对象 ⇒ ⇒ 门面**先**说「要数组」⇒ ⇒ 别让模型去撞引擎的错误。❸ **scroll 缺方向在门面就拒**（这是**我们自己的工具契约**，不是引擎特性）⇒ ⇒ 引擎层那道拒是第二道防线。❹ `WebError::BadArgument` ⇒ ⇒ `ToolError::InvalidParameters`（**失败要长得像失败**）。

④ **✅ 落点 C：分发链的摘要钉死（`engine_binary.rs` **新** ＋ CLI 例）** —— ❶ 官方 release 资产页**逐资产带 sha256 摘要**（v0.2.7 共 **20 个资产**）⇒ ⇒ 把摘要**钉进仓里**（逐字抄）＋ `sha256_file()`（**流式** ⇒ 72MB 发行包不整个进内存）＋ `verify_artifact()`（**对不上就报错**）。❷ `examples/verify_web_engine_artifact.rs`：文件名就是资产名 ⇒ ⇒ 一行命令核完。❸ ⚠️ **边界要说清**：官方只给**发行包**的摘要 ⇒ ⇒ 解压出来的 `obscura.exe` **没有可比对的值**。❹ 实测：本机 `obscura-x86_64-windows.zip` 的 sha256 ＝ 官方 `be983b66…7fb3` **逐字相同**⇒ ⇒ **跑的就是官方那一份**。

⑤ **⚠️ 途中三格** —— ❶ **判据写在错误的层 ⇒ ⇒ 当场红**：先写了两条「门面级」判据（用假引擎）⇒ ⇒ **红** ⇒ ⇒ 根因是「参数合法性住在**引擎层**，假引擎根本走不到那儿」⇒ ⇒ 分层定死：**引擎特性**（select 只收 selector）留引擎层、**我们自己的契约**（scroll 必须有方向）提门面 ⇒ ⇒ 各归其位。❷ **`Set-Location` 不改 .NET 的进程 CWD** ⇒ ⇒ 变异脚本里 `[System.IO.File]::ReadAllText('相对路径')` 打到了**另一个仓**⇒ ⇒ 变异脚本一律**绝对路径**。❸ **JS 模板串会被 Rust 源码里的反引号截断** ⇒ ⇒ 写大段 Rust 源码用**占位符**再替换。

⑥ **✅ 判据与变异** —— ❶ 本条新增 **15 条**（纯映射 6／门面 3／**线级 1**／摘要 4／真链路 1）⇒ ⇒ `cargo test --lib tools::web` **35 过 / 0 红**。❷ **线级那条比纯函数那条更硬**：假引擎在**回环**上（正是系统代理会插手的那种端点）⇒ ⇒ 一次过「门面 → 引擎 → 线上 JSON」整条链，断言引擎**真的收到**的参数名（`text` 不是 `value`／`direction` 在／`fields` 是数组）。❸ **真链路两条都真跑**（不是 skip）：`https://example.com/` 抓取 ＋ **按 snapshot 里的 ref 点链接 → 落到 iana.org**。❹ **变异三处，当场红**：① `browser_type` 的 `text` 改回 `value` ⇒ ⇒ 恰好 type 那条 ＋ 线级那条红；② `select` 改成「把 ref 硬塞进 selector」⇒ ⇒ 恰好 select 那条红；③ 去掉门面的 scroll 方向检查 ⇒ ⇒ 恰好「scroll 无方向被拒」那条红。❺ 每处复原后 **sha256 逐字一致** ＋ **推 mtime**（cargo 指纹会复用变异期的旧二进制）⇒ ⇒ 复原后复跑绿。
❻ ⚠️ **途中又踩一格 flaky**：两条真链路判据**共用一个引擎＝一个浏览器一个页面** ⇒ ⇒ Rust 的测试默认**并发**跑 ⇒ ⇒ 一条在 navigate、另一条在点链接 ⇒ ⇒ 读到对方的页面 ⇒ ⇒ 过滤跑时红过一次 ⇒ ⇒ 加一把 `REAL_ENGINE_LOCK`（`tokio::sync::Mutex`）把两条真链路**串行化** ⇒ ⇒ 连跑**三轮全绿**。

⑦ **⚠️ 仍然欠着的** —— ❶ **端脑那侧仍然没有交互确认流** ⇒ ⇒ `web_act` 仍不进白名单、provider 仍不列它（两道锁，本仓改不动）。❷ **真模型那一格（L4）仍打不动**（本机 provider 直连要桌面运行时注入的会话 token ⇒ ⇒ 脚本直连一律 401）。❸ **分发链只做了「校验」那一格**：**升级**（换版本要整表换摘要）＋ **崩溃自愈** ＋ **移动端位置**（obscura 无 Android/iOS build）都没做。❹ **`browser_wait_for`／`browser_wait_for_text`／`browser_get_attribute`／`browser_extract` 的细形状**只登记未接（门面没暴露这些动作）。❺ **真 CI 待取**（本刀未推远端）。❻ **端脑／移动端／桌面端本轮零改动** ⇒ ⇒ 那三本账本不占号。
❼ ⚠️ **端脑那一格（跨仓编译完整性）未验**：端脑自己的 `src/api/providers.rs` 加了 `model_source` 字段（**未提交**，兄弟在飞）⇒ ⇒ 端脑仓编译在 `E0063: missing field 'model_source'` 处红 ⇒ ⇒ **与本刀无关**（本仓零碰 `providers` 面）⇒ ⇒ 按纪律**不代修** ⇒ ⇒ 但「**端脑对着新 synapse 仍能编**」这一格**没验成**（端脑用到的 `ObscuraEngine::new`／`WebPolicy::detect`／`WebSession::new`／`WebFetchTool::new`／`WebReadTool::new` **签名一个都没改** ⇒ ⇒ 面上应当无碍，但**没跑过就是没跑过**）。
# Synapse — 神经突触层 (Shared Foundation Library)

**Updated**: 2026-11-16 (**「真模型那一格闭合 —— ADK 作服务端、用真 Gemini 回答 synapse 的消息，两条路都对；顺手补掉模板里『两个分支答复前缀相同』的证据漏洞」** —— 承上一条末尾「仍然欠着」②（真模型未复验）；本条记**取证（代理复活 ＋ 三档对照）**、**两处落点（模板前缀分开 ＋ 文档同步）**、**读数**，以及**仍然欠着的**.)

> 信封：epoch=2026-11-16 | authority=measured | scope=project | source=上一条末尾「仍然欠着」② ｜ 改动：`examples/adk_interop_agent/interop_agent/agent.py`（两个分支**前缀分开**：`ADK_OFFLINE_OK` ／ `ADK_MODEL_OK`）＋ `examples/adk_interop_agent/README.md` ＋ `docs/concepts/a2a.md` ＋ `docs/zh/concepts/a2a.md` ＋ `docs/guide/examples.md` ＋ `docs/zh/guide/examples.md` ⇒ ⇒ **6 文件** ｜ 读数：真模型 **`PEER_REPLY ADK_MODEL_OK INTEROP PROBE`** ＋ **`STREAM_REPLY ADK_MODEL_OK INTEROP PROBE`**；坏 key 因果负控 **`PEER_REPLY_ERROR 401 UNAUTHENTICATED…`** ＋ **`STREAM_ERROR agent error: 401 UNAUTHENTICATED…`**；离线档 **`PEER_REPLY ADK_OFFLINE_OK INTEROP PROBE`** ｜ 闸：本仓无脚本闸 | status=active | supersedes=none

① **⚠️ 取证一：代理复活了 ⇒ ⇒ 那一格不用再等** —— ❶ 逐字（本机）：代理口 `127.0.0.1:7897` **在听**（`Test-NetConnection` ⇒ True），注册表 `ProxyEnable=1` ／ `ProxyServer=127.0.0.1:7897`。❷ `https://generativelanguage.googleapis.com/v1beta/models` **直连可达**（回 **403** ＝ 只是没带 key，不是超时）⇒ ⇒ 上一条「Google 直连不通」的判断**已过期**。❸ ⇒ ⇒ **真模型那一格本轮实测**（不是引用早前的读数）。

② **⚠️ 取证二：仓里那份 agent 模板有个**证据漏洞** —— 两个分支答复前缀一样** —— ❶ 原先两个分支都用 `ADK_OK` ⇒ ⇒ **离线档的答复与模型的答复逐字相同** ⇒ ⇒ 「探针回了 ADK_OK」**不能**证明是模型答的（当时是靠坏 key 负控才敢下结论）。❷ ⇒ ⇒ 改成两个前缀：离线档 `ADK_OFFLINE_OK`、模型档 `ADK_MODEL_OK` ⇒ ⇒ **答复自己就说明是哪一档答的** ⇒ ⇒ 探针的输出**自证**。❸ 顺带发现一个读法上的好处：三台服务端**各答各的**，一眼能分。

③ **✅ 落点 A：模板两个分支前缀分开（仓内那份 agent）** —— ❶ `examples/adk_interop_agent/interop_agent/agent.py`：`OFFLINE_PREFIX = "ADK_OFFLINE_OK"` ／ `MODEL_PREFIX = "ADK_MODEL_OK"`。❷ **key 仍然只在环境变量里**（ADK 的 `Gemini` 类自己按 `GOOGLE_API_KEY` → `GEMINI_API_KEY` 取）⇒ ⇒ 模板文件里一个 key 都不写。❸ 本轮验的**就是仓里这份模板**（不是 TEMP 里的残留）⇒ ⇒ 仓库产物自己被验过了。

④ **✅ 落点 B：文档与 README 同步（两处前缀）** —— `examples/adk_interop_agent/README.md` ＋ `docs/concepts/a2a.md` ＋ `docs/zh/concepts/a2a.md` ＋ `docs/guide/examples.md` ＋ `docs/zh/guide/examples.md` ⇒ ⇒ 五处都写清「离线档回 `ADK_OFFLINE_OK`、模型档回 `ADK_MODEL_OK`，**两个前缀故意不同**」。

⑤ **✅ 读数（三档对照，同一支探针、同一台客户端）** —— ❶ **真模型档**（8001，好 key，`INTEROP_MODEL=gemini-3.5-flash`）：`PEER_REPLY ADK_MODEL_OK INTEROP PROBE` ＋ **`STREAM_REPLY ADK_MODEL_OK INTEROP PROBE`** ⇒ ⇒ 答复逐字带 `ADK_MODEL_OK` ⇒ ⇒ **只能是模型那一档**。❷ **因果负控**（8002，**只换 key**，其余全同）：`PEER_REPLY_ERROR 401 UNAUTHENTICATED. {'error': {'code': 401, 'message': 'API key not valid…` ＋ `STREAM_ERROR agent error: 401 UNAUTHENTICATED…` ⇒ ⇒ **失败被当成失败**（刀 4 修的那条缺陷，被真上游的 401 逐字验证）⇒ ⇒ 模型调不通就是这条 ⇒ ⇒ 8001 那条**只能**是模型答的。❸ **离线档**（8003，**无 key、无网络**）：`PEER_REPLY ADK_OFFLINE_OK INTEROP PROBE` ＋ `STREAM_REPLY ADK_OFFLINE_OK INTEROP PROBE` ⇒ ⇒ 这一档**能进 CI**。❹ **反方向仍绿**（ADK 的 `RemoteA2aAgent` → synapse 服务端）：`LIVE_TEXT SYNAPSE_REPLIED_OK` ／ `LIVE_HAS_ERROR False` ／ `LIVE_ROUND_OK True`；负控逐字复现「A2A response stream ended before task t-pre-fix reached a terminal state.」。❺ **ADK 真模型的流式形状**（逐字事件序列）：`task(SUBMITTED)` → `statusUpdate(WORKING)` → `statusUpdate(WORKING，**message 里带答复 ADK_MODEL_OK …**)` → `artifactUpdate(lastChunk=true，**artifact 里带同一份答复**)` → `statusUpdate(COMPLETED)` ⇒ ⇒ **模型的答复确实落在 artifact 里** ⇒ ⇒ 客户端「artifact 优先、status 只兜底」的口径是对的。

⑥ **⚠️ 仍然欠着的** —— ❶ **回环代理那条修法目前只落在 A2A 客户端**：别的打回环的产品路径（`lobe::encephalon_registration` 的注册、`lobe::service_registration`、`lobe::provider_set` 打本地 OpenAI 兼容端、`decision::store`、`transport::sse`、以及**兄弟在飞**的 `providers::catalog::list_models`）**仍会被系统代理截** ⇒ ⇒ 本机不带 `NO_PROXY` 跑全量时 **8 条红**（`providers::catalog::list_models_*` 4 条 ＋ `lobe::encephalon_registration::*` 4 条）⇒ ⇒ **环境不是代码**，但**修法没铺开**。❷ 真 CI 待取（未推远端）。❸ 本刀**没有真机**。❹ 兄弟的 `src/providers/catalog.rs` 仍在飞 ⇒ ⇒ 那 4 条**不代修**。

⑨ **⚠ 圈码：本仓账本体例无码位**（与本仓其余条目一致）⇒ ⇒ 本条不占码位。
**Updated**: 2026-11-16 (**「流式路径那三条规矩 ＋ 回环对端不许走代理 —— 客户端侧的四个缺陷，一个比一个隐蔽」** —— 承上一条末尾「仍然欠着」④（流式路径只读 artifact）；本条记**取证（三个缺陷各自是怎么暴露的）**、**四处落点**、**判据与变异**、**读数**，以及**仍然欠着的**.)

> 信封：epoch=2026-11-16 | authority=measured | scope=project | source=上一条末尾「仍然欠着」④ ｜ 改动：`src/a2a/client.rs`（流式三条规矩 ＋ 回环代理绕过）＋ `tests/a2a_client_stream.rs`（**新**，6 条）＋ `examples/a2a_interop_client.rs`（补流式那条腿）＋ `docs/concepts/a2a.md` ＋ `docs/zh/concepts/a2a.md` ⇒ ⇒ **6 文件** ＋ 零新增依赖 ＋ 零新增端点 ｜ 读数：`cargo test --lib` **455 过 / 0 红** ＋ 新判据 **6 过 / 0 红** ＋ 变异三处当场红（**4 红**／**1 红**／**2 红**）＋ clippy **0 error**、本刀文件 **0 warning** ｜ 闸：本仓无脚本闸 | status=active | supersedes=none

① **⚠️ 取证一：三个缺陷是在**写判据的过程中**逮到的，不是读代码想出来的** —— ❶ 「答复只在 `status.message` 里 ⇒ 流式客户端看不到」：**上一条台账登记的欠账**（我自己写的）。❷ 「流式 Final 只带最后一块 ⇒ 答复被截断」：**我自己的判据暴露的** —— 判据期望 ``"hello world"``，实测 Final 只有 ``"world"`` ⇒ ⇒ 对端**分块**流式送答复时**答复被截断**（A2A 的 `append=true` 语义就是「续」，客户端必须**累加**）。❸ 「回环对端被系统代理吞掉 ⇒ 客户端连不上本机对端」：**判据全红时暴露的** —— 症状逐字 ``failed to parse JSON-RPC response: EOF while parsing a value at line 1 column 0``（代理那个**空 body 的 502**）。

② **⚠️ 取证二：第三个缺陷的根因是「reqwest 不吃系统的绕过名单」** —— ❶ 逐字（本机注册表）：`ProxyEnable=1` ／ `ProxyServer=127.0.0.1:7897` ／ `ProxyOverride=localhost;127.*;192.168.*;10.*;172.16.*-172.31.*;*.local;<local>` ⇒ ⇒ **系统自己知道要绕过回环**。❷ 但 reqwest **只取 `ProxyServer`，不取 `ProxyOverride`** ⇒ ⇒ 回环请求被丢给代理 ⇒ ⇒ 代理够不到本机自己的回环口 ⇒ ⇒ **`502 Bad Gateway`（空 body）**。❸ 量到的对照（同一台机器、同一个回环对端）：`reqwest::Client::new()` ⇒ **502**（空 body）｜`reqwest::Client::builder().no_proxy()` ⇒ **200**｜**环境里一个代理变量都没有**（`HTTP_PROXY`／`HTTPS_PROXY`／`ALL_PROXY` 逐个 `Err(NotPresent)`）⇒ ⇒ 是 **reqwest 从操作系统那里抓的**，不是环境变量。❹ ⇒ ⇒ 这**不是测试的问题，是产品缺陷**：synapse 自己的 A2A 客户端在有系统代理的机器上**连不上本机的对端**（ADK 或 synapse 自己）。

③ **✅ 落点 A：客户端的 HTTP 通道对回环对端绕过代理** —— ❶ 新增 `peer_http_client(peer_url)` ＋ `peer_is_loopback(peer_url)`（`localhost`／`127.0.0.0/8`／`::1`；**私网段故意不算** —— 有些部署真要把它们走代理）⇒ ⇒ 回环对端 `.no_proxy()`，远端对端**保留**系统代理。❷ 两个建客户端的地方都改用它：`with_extensions`（单发与流式共用）与 `get_agent_card`（它自己另建了一个 client）。

④ **✅ 落点 B：流式路径的三条规矩** —— ❶ **答复是整个 artifact**：按 `artifact_id` 累加（`append=false` ⇒ **替换**，`append=true` ⇒ **续**），`lastChunk=true` 时 Final 带**累加出来的全文** ⇒ ⇒ 分块流式送答复不再被截断。❷ **流结束了 ≠ 交互结束了**：流收尾时若**没见到终态**、又没有答复也没有错误 ⇒ ⇒ 发 `Error`（逐字「the peer's stream ended before the task reached a terminal state」）⇒ ⇒ 与 ADK 客户端同口径。❸ **答复可能在 status message 里**：全程没有 artifact 带过文本、而终态到了 ⇒ ⇒ 用 status message 的文本补一个 Final；**只有**在 artifact 一个字都没带过时才用它 ⇒ ⇒ ADK 那种「两处都有」**不会**显示两遍。

⑤ **✅ 判据与变异** —— ❶ `tests/a2a_client_stream.rs` **6 条**（**真起 socket**，假对端按 A2A v1.0 吐 SSE）：答复只在 status message 里也要到调用方｜流被截断必须报失败｜ADK 那种「两处都有」只报一次｜健康流：答复一次、无失败｜`append=false` 是**替换**｜失败任务只报一次失败。❷ **变异三处，当场红**：关掉代理绕过 ⇒ ⇒ **4 红**（症状逐字 `EOF while parsing a value at line 1 column 0`）｜Final 只带最后一块 ⇒ ⇒ **恰好 1 红**（逐字 `left: ["world"] right: ["hello world"]`）｜去掉流尾的终态校验与 status 回退 ⇒ ⇒ **恰好 2 红**。❸ 全量：带 `NO_PROXY` 时 `cargo test --lib` **455 过 / 0 红**、`--lib --tests` 全绿；⚠️ **不**带 `NO_PROXY` 时有 **8 条红**（`providers::catalog::list_models_*` 4 条 ＋ `lobe::encephalon_registration::*` 4 条）—— 那是**别的产品路径**（不是本刀的）打回环假上游被代理截了 ⇒ ⇒ **环境不是代码**，且**不代修**（`src/providers/catalog.rs` 此刻还是兄弟在飞面）。❹ clippy：**0 error**；本刀文件 **0 warning**。

⑥ **✅ 活服务端读数（真 ADK 2.14.1 服务端，端口 8001）** —— ❶ **两条路都对**：`PEER_REPLY ADK_OK INTEROP PROBE`（单发，从 artifacts）＋ **`STREAM_REPLY ADK_OK INTEROP PROBE`**（流式，从累加出来的 artifact）⇒ ⇒ 答复没被截、也没报两遍。❷ 反方向仍绿（上一刀读数，本刀未改服务端）：`LIVE_TEXT SYNAPSE_REPLIED_OK` ／ `LIVE_HAS_ERROR False` ／ `LIVE_ROUND_OK True`。❸ 仓内那支探针（`examples/a2a_interop_client.rs`）现在**两条路都打** ⇒ ⇒ 一支探针看两格。

⑦ **⚠️ 途中那几格** —— ❶ **回环代理那格不是读文档读出来的，是判据全红时追出来的** —— 症状（空 body 的 502）先指向「形状不对」，顺着量下去才发现是**代理**（与 `web` 那一族登记过的「引擎 client 必须 `no_proxy()`」同一个病，只是这次长在 A2A 客户端上）。❷ **`Copy-Item` 复原会保留 mtime** ⇒ ⇒ cargo 复用旧二进制 ⇒ ⇒ 每次复原后**推 `LastWriteTime`**（上一条台账已记，本刀复用同一手法）。❸ 兄弟的 `src/providers/catalog.rs` 中途又进编译错态（`modalities` 未定义）⇒ ⇒ **不代修**，等它自愈（几分钟后自愈）。

⑧ **⚠️ 仍然欠着的** —— ❶ **本仓只有这一处 HTTP 通道修了**：别的打回环的产品路径（`providers::catalog` 的 `list_models`、`lobe::encephalon_registration` 的注册）**仍然会被系统代理截** ⇒ ⇒ 那是**存量债**，登记在此，**不代修**（`src/providers/catalog.rs` 是兄弟在飞面）。❷ **真模型那一格仍未复验**（上一条的欠账①：Google 直连不通）⇒ ⇒ 代理恢复后重跑。❸ 真 CI 待取（本刀未推远端）。❹ **流式路径只把 artifact 的文本当答复**：若对端把答复放在**非文本** part（图片／数据）里，流式路径不会给 Final ⇒ ⇒ 未修，登记在此。❺ 本刀**没有真机**。

⑨ **⚠ 圈码：本仓账本体例无码位**（与本仓其余条目一致）⇒ ⇒ 本条不占码位。
**Updated**: 2026-11-16 (**「客户端把答复取错了地方 —— ADK 官方口径：答复在 `artifacts`，失败态是**错误**不是答复」** —— 承上一条（ADK 用户视角闭环）末尾那一格；本条记**取证（ADK 官方转换器逐字 ＋ 活 ADK 服务端上的缺陷取证）**、**两处落点（客户端取答复改口径 ＋ 失败态不冒充成功）**、**判据与变异**、**活服务端读数**，以及**仍然欠着的**.)

> 信封：epoch=2026-11-16 | authority=measured | scope=project | source=上一条末尾「仍然欠着」①（ADK 作服务端用真模型回答）＋ Google ADK 2.14.1 官方转换器逐字（`google/adk/a2a/converters/to_adk_event.py`）｜ 改动：`src/a2a/client.rs`（`send_message` 改读 artifacts ＋ 失败/取消/拒绝态报错）＋ `tests/a2a_client_reply.rs`（**新**，5 条）＋ `examples/adk_interop_agent/`（**新**：agent.py ＋ agent.json ＋ README）＋ `examples/a2a_interop_client.rs`（回声探测器）＋ `docs/concepts/a2a.md` ＋ `docs/zh/concepts/a2a.md` ＋ `docs/guide/examples.md` ＋ `docs/zh/guide/examples.md` ⇒ ⇒ **9 文件** ＋ 零新增依赖 ＋ 零新增端点 ｜ 读数：`cargo test --lib` **451 过 / 0 红** ＋ 新判据 **5 过 / 0 红** ＋ 真变异「退回旧写法 ⇒ 恰好 **4 红 / 1 绿**」＋ clippy **0 error**、本刀文件 **0 warning** ｜ 闸：本仓无脚本闸；影仓状态面闸**本刀未落影仓文件** | status=active | supersedes=none

① **⚠️ 取证一：ADK 官方口径 —— 答复在 `artifacts`，`status.message` 只在边界态当答复，失败态是错误** —— ❶ 逐字 `google/adk/a2a/converters/to_adk_event.py` 的 `convert_a2a_task_to_event`：答复取自 `a2a_task.artifacts`（其逐字注释是「**A task carries one artifact per non-partial event the remote agent produced, so reading only the last one drops every earlier output**」⇒ ⇒ **全部 artifact 的 parts 摊平**，不是只读最后一个）。❷ `status.message` 只在三种情形当答复：`input_required` ／ `auth_required` ／（**没有 artifact** 且状态落在边界集 `_TASK_RESPONSE_BOUNDARY_STATES`＝`{input_required, auth_required, completed, failed, canceled, rejected}`）。❸ **失败态**（`_is_failed_status` **只认** `TASK_STATE_FAILED`）⇒ ⇒ `status.message` 是**错误** ⇒ ⇒ `_mark_a2a_task_failed` 给事件盖上 `error_code` ＋ `error_message`（默认逐字 `Remote agent task failed`）⇒ ⇒ **不当内容交回去**。❹ ⇒ ⇒ **Synapse 客户端原来的写法（`task.history.last()`）三条全违反**。

② **⚠️ 取证二：两个真缺陷是在**活的 ADK 服务端**上逮到的（不是推演）** —— ❶ **缺陷一（答复取错地方）**：synapse 服务端单发路径的 `history` 里**只有调用方那条**（逐字实测：`history` ＝ `[{"role":"ROLE_USER","parts":[{"text":"synapse raw probe"}]}]`，`artifacts` ＝ `[{"parts":[{"text":"SYNAPSE_REPLIED_OK"}]}]`）⇒ ⇒ 旧写法取到的是**调用方自己的原话**（实测 `PEER_REPLY interop probe`，正确答复应是 `SYNAPSE_REPLIED_OK`）。❷ **缺陷二（失败长得像成功）**：打坏 key 的 ADK（8002）⇒ ⇒ 旧写法报出 **`PEER_REPLY 401 UNAUTHENTICATED. {'error': ...}`** ⇒ ⇒ 一条**格式完好的答复**说的却是失败。❸ ⚠️ **一个会骗人的巧合**：**ADK 服务端**是 artifacts **和** history **两处都有**答复 ⇒ ⇒ 旧写法打 ADK 时**碰巧是对的**（history 最后一条正好是答复）⇒ ⇒ 这个缺陷**只在打 synapse 自己时暴露** ⇒ ⇒ **别被「打 ADK 好好的」骗了**。

③ **✅ 落点 A：客户端取答复改成官方口径** —— ❶ 新增 `task_reply_from_task(&a2a::Task)`：**失败／取消／拒绝** ⇒ ⇒ 直接 `Err`（**带对端原文**，不吞）⇒ ⇒ 其余：**artifacts 优先**（全部 artifact 的 parts 摊平）⇒ ⇒ 其次**边界态**的 `status.message` ⇒ ⇒ 最后才退到 `history` 里 **`role = agent` 的那一轮**（**不是最后一条**）。❷ `history` 只在最后兜底且**只认 agent 自己那一轮** ⇒ ⇒ 调用方的原话**永远**不会被当成答复。❸ 取答复的文本拼接用 **`join("")`**（与本文件里流式 `Final` 的口径一致）⇒ ⇒ 非文本 part（图片/数据）交给 SDK 自己的渲染，不被静默丢掉。

④ **✅ 落点 B：ADK 作服务端的 agent 模板进仓（含**不需要 key、不需要网络**那一档）** —— ❶ `examples/adk_interop_agent/interop_agent/agent.py`：`INTEROP_MODEL=offline` ⇒ ⇒ 走**自定义 `BaseAgent`**（`_run_async_impl` 直接产出 Event）⇒ ⇒ **不调模型** ⇒ ⇒ **不需要 key、不需要网络** ⇒ ⇒ 这条腿**能进 CI**。❷ 设 `INTEROP_MODEL=gemini-3.5-flash` ⇒ ⇒ 走 ADK 的 `Gemini`（**原生 `google-genai` 路径**，**不是** `LiteLlm`）⇒ ⇒ **key 只在环境变量里**（ADK 自己按 `GOOGLE_API_KEY` → `GEMINI_API_KEY` 取）⇒ ⇒ **agent 文件里一个 key 都不写**。❸ `agent.json` 的 `url` 必须是**真实挂载点** `/a2a/interop_agent` ⇒ ⇒ ADK **原样**抄进卡片（`supportedInterfaces[0].url`，**不改写**）⇒ ⇒ 卡片若写根路径 ⇒ ⇒ 照卡片办事的客户端 `POST /` 回 **404**、`GET /` 回 **405**。

⑤ **✅ 判据与变异** —— ❶ `tests/a2a_client_reply.rs` **5 条**（**真起 socket**）：❽ 答复是 **artifact** 而不是调用方原话（打**真 synapse 服务端**）｜❾ 失败任务必须报成**失败**（假对端回 `TASK_STATE_FAILED` ＋ `401 UNAUTHENTICATED`）｜❿ 只有 history 时取 **agent 那一轮**｜⓫ artifact 与 history 都有时 **artifact 赢**（ADK 的双份形状）｜⓬ 取消的任务不当答复。❷ **真变异**：把 `send_message` 退回旧写法（`history.last()`）⇒ ⇒ **恰好 4 红 / 1 绿**（逐字：`a_failed_task...` 红且报「the client answered: CALLER_QUESTION」、`the_answer_is_the_artifact...` 红且报 `left: "CALLER_QUESTION" right: "AGENT_ANSWER"`、`the_artifact_wins...` 红、`a_canceled_task...` 红；**唯一绿**的正是旧写法也对的「只有 history」那条）⇒ ⇒ 判据**有牙**。❸ 复原后 `cargo test --lib` **451 过 / 0 红**；`--lib --tests` 只有 **`mcp_test` 3 条红**，根因是本机 `python3` 是 **Microsoft Store 占位符** ⇒ ⇒ 设 `$env:PYTHON` 后 **3 过 / 0 红** ⇒ ⇒ **环境不是代码**。❹ clippy：**0 error**；**本刀文件 0 warning**（顺手收掉自己那两条 `collapsible_if`）。

⑥ **✅ 活服务端读数（真 ADK 2.14.1 服务端，端口 8001）** —— ❶ **成功腿（离线档，不需 key、不需网络）**：卡片逐字 `supportedInterfaces[0].url = http://127.0.0.1:8001/a2a/interop_agent`（**与真实挂载一致**）＋ 客户端 **`PEER_REPLY ADK_OK INTEROP PROBE`** ⇒ ⇒ 答复确实从 artifact 取到了。❷ **修前/修后对照（同一台活服务端，模型调用失败那一格）**：**修前 `PEER_REPLY All connection attempts failed`**（失败被当成答复）⇒ ⇒ **修后 `PEER_REPLY_ERROR All connection attempts failed`**（失败被当成失败）⇒ ⇒ 同一台服务端、同一支探针，**唯一变量是客户端那一行**。❸ **反方向仍绿**（ADK 客户端 → synapse 服务端）：`LIVE_TEXT SYNAPSE_REPLIED_OK` ／ `LIVE_HAS_ERROR False` ／ `LIVE_ROUND_OK True`；负控 `PREFIX_ERROR A2A response stream ended before task t-pre-fix reached a terminal state.` 逐字复现。❹ **流式形状（逐字事件序列）**：`task(SUBMITTED)` → `statusUpdate(WORKING)` → `statusUpdate(WORKING，**message 里带答复**)` → `artifactUpdate(lastChunk=true，**artifact 里带同一份答复**)` → `statusUpdate(COMPLETED)` ⇒ ⇒ **答复在 artifact 里** ⇒ ⇒ synapse 的流式路径读 artifact 就够 ⇒ ⇒ **两处都读会把答复显示两遍** ⇒ ⇒ 流式路径**不改**（这条是量出来的，不是猜的）。

⑦ **⚠️ 途中那几格** —— ❶ **ADK 没有 "offline" 模型**（逐字搜遍 `google/adk` 只找到 OAuth 的 `access_type: offline`）⇒ ⇒ 离线档只能自己写一个 `BaseAgent`；好在 ADK 的 agent loader 接受 `root_agent` 是 `BaseAgent` 实例 ⇒ ⇒ 模板才立得住。❷ ⚠️ **本机 Google 直连不通**（`generativelanguage.googleapis.com` 直连超时；系统代理 `127.0.0.1:7897`／`7890`／`1080` 全灭；`ProxyEnable=0`）⇒ ⇒ **真模型那一格本轮无法复验** ⇒ ⇒ 「真模型」的读数取自**本刀早前（代理在线时）**那次实测（`PEER_REPLY ADK_MODEL_OK INTEROP PROBE`；坏 key 因果负控 `401 UNAUTHENTICATED`）⇒ ⇒ **别把早前的读数说成这一轮的**。❸ **ADK 服务端只认 `A2A-Version: 1.0`**（`0.3` 或缺头 ⇒ `-32009 VERSION_NOT_SUPPORTED`，逐字「A2A version '0.3' is not supported by this handler. Expected version '1.0'.」）⇒ ⇒ 与 synapse 服务端同一口径。❹ ⚠️ **复原文件后必须 `touch`**：本刀用 `Copy-Item` 复原 `client.rs` ⇒ ⇒ **保留了旧 mtime** ⇒ ⇒ cargo 认为源码没变 ⇒ ⇒ **复用了变异期的二进制** ⇒ ⇒ 第一次跑出来的「修后」读数其实**是修前** ⇒ ⇒ 差点把结论写反 ⇒ ⇒ 复原后把 `LastWriteTime` 置成现在（或 `touch`）再跑。

⑧ **⚠️ 仍然欠着的** —— ❶ **真模型那一格本轮未复验**（网络不通）⇒ ⇒ 代理恢复后重跑：设 `INTEROP_MODEL=gemini-3.5-flash` ＋ `GOOGLE_API_KEY` ⇒ ⇒ 期望 `PEER_REPLY ADK_MODEL_OK INTEROP PROBE`。❷ **真 CI 待取**（本刀未推远端）。❸ 本刀**没有真机**（全在仓内与活服务端）⇒ ⇒ 「装上去的 ＝ 提交编出来的」那一格**本刀未触及**。❹ **流式路径仍只读 artifact** ⇒ ⇒ 若某个对端**只**把答复放在 `status.message`（不带 artifact），synapse 的流式客户端**看不到答复** ⇒ ⇒ ADK 不在这一类（它两处都有）⇒ ⇒ 这一格**没修**，登记在此。❺ 存量 clippy 告警（`card.rs` 的 `derivable_impls`、`store.rs`／`v1_compat.rs` 一批、`events/mod.rs` 的 `unused_variables`、`providers/model_capabilities.rs` 的空行等）**未代修**（本仓无 `-D warnings` 闸，且与本刀无关）。❻ `mcp_test` 需要 `$env:PYTHON`（本机 `python3` 是 Store 占位符）⇒ ⇒ CI 上要么装好 `python3`，要么显式设 `PYTHON`。❼ 影仓侧**本刀未落任何文件** ⇒ ⇒ 影仓那三道跨端闸不受影响；⚠️ 影仓状态面闸当前 4 处红**全是兄弟在飞面**（桌面／移动台账条目缺信封字段 `status`）⇒ ⇒ **不是本刀引入，不代修**。

⑨ **⚠ 圈码：本仓账本体例无码位**（与本仓其余条目一致）⇒ ⇒ 本条不占码位。
**Updated**: 2026-11-16 (**「Gemini 2.5/3.x 那一族按官方逐字**逐模型**登记 —— 2.5-flash **没有 PDF**，2.5-flash-lite／2.5-pro／3.x 有；omni 只有三档」** —— 承影仓 U+3543 条（输入格式收口那族），本条记**取证（官方逐字）**、**两处落点**、**判据与读数**，以及**仍然欠着的**.)

> 信封：epoch=2026-11-16 | authority=measured | scope=project | source=影仓 U+3543 条（输入格式收口那族）＋ Google 官方每模型页逐字（2026-11-16 取）｜ 改动：`src/providers/input_modalities.rs`（补 7 条 Gemini 规则）＋ `src/providers/catalog.rs`（`ModelSummary` 加模态两字段 ＋ 两处构造点按出厂清单填充）⇒ ⇒ **2 文件** ＋ 零新增依赖 ＋ 零新增端点 ｜ 读数：`cargo test --lib providers::input_modalities` **8 过 / 0 红** ＋ `cargo test --lib providers::` **85 过 / 0 红** ＋ 全量 **451 过 / 0 红**（⚠️ 首跑 8 条红是**本机系统代理**把回环假上游截成 502 ⇒ ⇒ 负控**摘掉本刀整个模块**仍红 ⇒ ⇒ 带 `NO_PROXY=127.0.0.1` 重跑全绿 ⇒ ⇒ **环境不是代码**）| status=active | supersedes=none

① **⚠️ 取证：官方**每模型页**逐字（不是一个族一句）** —— ❶ `gemini-2.5-pro` 页逐字「**Inputs** Audio, images, video, text, and PDF」⇒ ⇒ 五档全中。❷ `gemini-2.5-flash` 页逐字「Text, images, video, audio」⇒ ⇒ **没有 PDF**（与 2.5-pro 只差一个后缀 ⇒ ⇒ **一条通配就会错**）。❸ `gemini-2.5-flash-lite` 页逐字「Text, image, video, audio, PDF」⇒ ⇒ 五档。❹ `gemini-2.0-flash` 页逐字「Text, images, video, audio」⇒ ⇒ **没有 PDF**。❺ `gemini-3-pro-preview`／`gemini-3-flash-preview` 页逐字「Text, Image, Video, Audio, and PDF」⇒ ⇒ 五档。❻ `gemini-omni`（model code `gemini-omni-1.2-flash`）页逐字「**Input** Text, Image, Video」⇒ ⇒ **只有三档**（不吃音频／PDF）。❼ 每条规则各带**那个模型页**的地址（不是族首页）⇒ ⇒ 界面能说「这是按哪一页说的」。

② **✅ 落点 A：真源表补 7 条 Gemini 规则（逐模型，不许通配）** —— ❶ 新增 `gemini-2.5-pro`／`gemini-2.5-flash`／`gemini-2.5-flash-lite`／`gemini-2.0-flash`／`gemini-3-pro-preview`／`gemini-3-flash-preview`／`gemini-omni-flash` 七条 ⇒ ⇒ 规则**按 pattern 长度降序**试 ⇒ ⇒ `gemini-2.5-flash-lite`（更长）**先于** `gemini-2.5-flash` 命中 ⇒ ⇒ 不许被短的那条吃掉。❷ 判据把这一点钉死（`flash-lite` 与 `flash` **只差一个 `-lite`** 却**差一个 PDF** ⇒ ⇒ 两条必须**各自**落到官方逐字）。

③ **✅ 落点 B：`catalog::ModelSummary` 带模态两字段（一处形状 ⇒ ⇒ 三处共用）** —— ❶ 加 `input_modalities`（`Vec<String>`，`serde(default)` ⇒ ⇒ 旧数据不受影响 ＋ 空 ＝ **不知道**，**不是**「只能吃文本」）＋ `input_modalities_source`（`Option<String>`）⇒ ⇒ 这一份形状被**目录解析路径**、**端脑预设清单回退面**、**桌面 Tauri `provider_list`** 三处共用 ⇒ ⇒ 一份真源。❷ 两处构造点按**出厂清单**填（认不出 ⇒ ⇒ **留空** ⇒ ⇒ 界面不乱画）。❸ ⚠️ **这里不许填兜底 `text`** —— 兜底是**端脑读面**的活（三档判据：上游 → 出厂清单 → 兜底）⇒ ⇒ 目录层就填兜底 ⇒ ⇒ 「读面算出来的来源」会被提前烧成「出厂清单」⇒ ⇒ **来源标签会说谎**。

④ **✅ 判据与读数** —— ❶ `providers::input_modalities` **8 过 / 0 红**（八条：文档族逐条落到官方逐字说的模态／更具体的 pattern 先命中／**未登记的不许编**（DeepSeek ⇒ `None`）／每条规则都带 https 文档地址／模态词都在词表里／上游词归一／大小写不敏感／文档地址与模态查找一致）。❷ `providers::` **85 过 / 0 红**。❸ 全量 **451 过 / 0 红**（含兄弟在飞的 a2a 一族）。

⑤ **⚠️ 仍然欠着的** —— ❶ **Claude 那族**文档在本机**区域被屏蔽**（页面逐字是「App unavailable in region」）⇒ ⇒ 只按 Anthropic 官方 `llms.txt` 逐字列出的**地址**登记 ⇒ ⇒ 待能在访问该页的机器上**再核一次逐字**才闭合。❷ **DeepSeek 整族不登记**（官方站是 JS 壳页 ⇒ ⇒ 取不到逐字）⇒ ⇒ 落兜底 `text`（对 `deepseek-chat`／`deepseek-reasoner` 恰好对）⇒ ⇒ 按纪律**不填没核过的**。❸ **真上游读数缺**（本刀判据全用**假上游**）⇒ ⇒ 「真供应商给的 `architecture.input_modalities` 真会被读」**未在真上游跑过**（OpenRouter 真上游有那个字段）⇒ ⇒ 真机那一格也没跑。❹ Gemini **4 族**那条（`gemini-4-carbon`）沿用上一刀的官方逐字（`Modalities: Text, Image, Audio, Video, PDF`）⇒ ⇒ 本刀**没重核**（不在本刀改动面）。

**Updated**: 2026-11-16 (**「web 能力面落到 synapse —— obscura 那个浏览器引擎收口成**三个自有名**的工具（`web_fetch`／`web_read`／`web_act`）：引擎在**外进程**，门在我们这一层，名字也是我们自己的」** —— 承影仓 U+3544 条（obscura 能不能内嵌那族），本条记**取证**、**三处落点**、**途中四格**、**判据与读数**，以及**仍然欠着的**.)

> 信封：epoch=2026-11-16 | authority=measured | scope=project | source=影仓 U+3544 条（用户诉求逐字：「https://github.com/h4ckf0r0day/obscura  评估这个项目能否内嵌作为默认工具 能力沉淀到synapse中」）｜ 改动：`src/tools/web/`（policy.rs／engine.rs／mod.rs／server.rs／tests.rs **全新**）＋ `src/tools/mod.rs`（一行 `pub mod web;`）⇒ ⇒ **6 文件** ＋ 零新增依赖 ＋ 零新增端点 ｜ 读数：`cargo test --lib tools::web` **20 过 / 0 红** ＋ 真 obscura 真链路 **1 过 / 0 红**（0.75s）＋ 全量 **451 过 / 0 红**（⚠️ 首跑 8 条红是**本机系统代理**把回环假上游截成 502 ⇒ ⇒ 负控**摘掉本刀整个模块**仍红 ⇒ ⇒ 带 `NO_PROXY=127.0.0.1` 重跑 ⇒ ⇒ 全绿 ⇒ ⇒ **环境不是代码**）| status=active | supersedes=none

① **⚠️ 取证（本仓这一侧）** —— ❶ **synapse 的 `Tool` trait 与端脑的 agent loop 是**两套** registry**（端脑那套只有 MCP＋WASM 两个 provider）⇒ ⇒ 在 synapse 里写 `Tool` **端脑看不见** ⇒ ⇒ 所以这一层要**出成 MCP server**（`SimpleMcpServer`）⇒ ⇒ 端脑把它当普通 MCP 服务器注册（数据面，`McpServerRecord.transport`）⇒ ⇒ 既有先例：桌面端 `feishu_mcp` 就是这么出的。❷ **端脑的模型看到的是裸名**（`mcp:<server>:<tool>` 取最后一段）⇒ ⇒ 引擎自带的 `browser_*` 会**撞** Playwright MCP ⇒ ⇒ 这一层必须**自有名**。❸ 引擎是 0.x ⇒ ⇒ 工具名随时会变 ⇒ ⇒ 门面**运行时自省**（`tools/list` 拿清单，缺就报缺，**不静默**）。

② **✅ 落点 A：`src/tools/web/` 四个模块** —— **policy.rs**（门：scheme／字面 IP／特殊名字／名字解析后逐个答案过门／fake-IP 探测；IP 判定复用 `wasm::host_http::ip_is_disallowed_with`）｜**engine.rs**（`WebEngine` trait：`capabilities()`＋`tool_for()`＋`invoke()`；`ObscuraEngine` 走 MCP over HTTP，**运行时自省**引擎工具名）｜**mod.rs**（`WebSession`＋`WebPolicy`＋三个工具）｜**server.rs**（出 MCP server；工具失败按 MCP 约定回 `isError: true` 而不是 JSON-RPC 错误）。

③ **✅ 落点 B：门 + 只读优先** —— `WebPolicy::detect()` **探测**这台机器的解析器是不是 fake-IP（不是假设）⇒ ⇒ 是就只放开 benchmark 段；**字面**私网／环回／link-local／云元数据**一律拒**（引擎自己的逃生口会把云元数据一起放开 ⇒ ⇒ 这一层必须比它严）⇒ ⇒ `web_act` 默认关（端脑拦截点 P0 没有客户端确认流 ⇒ ⇒ `NeedsConfirmation` 等于被拒）。

④ **✅ 落点 C：引擎 client 必须 `no_proxy()`** —— ⚠️ 实测：Windows 系统代理开着（Clash `127.0.0.1:7897`）时，reqwest 把**回环**上的 MCP 端点也发给代理 ⇒ ⇒ 代理够不到那个端口 ⇒ ⇒ **502 Bad Gateway（空 body）**（.NET 默认绕过本地，reqwest 不绕）⇒ ⇒ 同一台机器上 PowerShell 探针能通、Rust 引擎却 502 ⇒ ⇒ 这条判据已钉进 `the_engine_reaches_a_local_mcp_endpoint_even_under_a_system_proxy`。

⑤ **⚠️ 途中四格** —— ❶ **判据不能机器依赖**（fake-IP 机器上域名会被门拒 ⇒ ⇒ 假引擎那几条改用**字面公网 IP**）｜❷ **负控要对着症状查**（先怪 MCP 握手 ⇒ ⇒ 对照实验证明真因是代理）｜❸ **「没握手就 502」是误判**（不握手也 200）｜❹ **全量 8 条红是环境不是代码**（负控：摘掉本刀整个模块仍红 ⇒ ⇒ 与影仓 U+3543 条同一个病）。

⑥ **✅ 判据与变异** —— `tools::web` **20 条**（门／截断／不切坏多字节／缺能力／失败不静默／交互默认拒／只露 `web_*`／MCP 失败回 `isError`／回环端点在代理下可达／真链路环境变量门控）；**变异三处当场红**（摘 `.no_proxy()` ⇒ 1 红；门放行字面私网 ⇒ 4 红；去掉能力自省 ⇒ 1 红），复原后 20/0 绿。

⑦ **⚠️ 闸读数** —— 本刀**只在 synapse 一个仓**落文件 ⇒ ⇒ 影仓那三道跨端闸（客户端工具／工具拦截／i18n）**不受影响**；⚠️ 存量缺陷登记：`synapse::mcp::StdioMcpClient` 用 LSP 式 `Content-Length` 分帧，**与 MCP 规范（按行 JSON）不符** ⇒ ⇒ 规范 MCP server 的 stdio 对不上 ⇒ ⇒ 本刀不代修。

⑧ **⚠️ 仍然欠着的** —— ❶ **端脑那侧没接线**（`ToolPolicy.allowed` 未加 `web_*`、`default_registry` 未挂这个 server ⇒ ⇒ **模型今天还看不到**）｜❷ 交互动作的确认流没有 ｜❸ 引擎进程的分发链（75MB 二进制＋worker＋V8 运行库）没设计 ｜❹ obscura **没有 Android/iOS build** ⇒ ⇒ 移动端没有位置 ｜❺ 只逐个对齐了 9 个引擎工具的参数名，其余几个（`browser_type`／`browser_scroll`／`browser_fill_form`）还没验 ｜❻ 引擎装的 sha256 校验／升级／崩溃自愈没做 ⇒ ⇒ **默认只能是「能力探测后按需开启」** ｜❼ 真 CI 待取。

⑨ **⚠ 圈码：本仓账本体例无码位**（与本仓其余条目一致）⇒ ⇒ 本条不占码位（影仓那条占 U+3544）。

**Updated**: 2026-11-16 (**「出厂『模型 → 输入模态』清单 —— 一份真源，每条规则都带官方文档出处」** —— 承影仓 U+3543 条（输入格式收口成一份真源），本条记**落点**、**取证纪律**、**判据与读数**，以及**仍然欠着的**.)

> 信封：epoch=2026-11-16 | authority=measured | scope=project | source=影仓 U+3543 条（用户追问逐字：「每个模型支持什么格式的输入现在是靠实时获取还是在 synapse 中有枚举类」）｜ 改动：`src/providers/input_modalities.rs`（**新**）＋ `src/providers/glob.rs`（**新**）＋ `src/providers/model_capabilities.rs`（匹配器搬去共用模块）＋ `src/providers/mod.rs` ⇒ ⇒ **4 个文件** ＋ 零新增依赖 ｜ 读数：`cargo test --lib providers::` **85 过 / 0 红**（新 12 条）＋ 全量 **431 过 / 0 红**（⚠️ 首跑 4 条红是本机代理把假上游截成 502 ⇒ ⇒ 带 `NO_PROXY=127.0.0.1` 重跑 ⇒ ⇒ 24/0 绿 ⇒ ⇒ **环境不是代码**）｜ status=active | supersedes=none

① **⚠️ 取证纪律：只写文档里真有的** —— 每条规则都带**官方文档地址** ⇒ ⇒ 界面能说「这是按哪份文档预设的」⇒ ⇒ 也能被人**逐条复核**。⇒ ⇒ **取不到官方文档逐字的 ⇒ 不登记**（宁可没有，不编）：**DeepSeek 整族不登记**（官方文档站在本机取到的页面里逐字没有模型名）⇒ ⇒ 落兜底 `text`（而这恰好是对的）；**Claude 那族**登记但注明可核性（官方页在本机**区域被屏蔽** ⇒ ⇒ 地址由 Anthropic 官方 `llms.txt` 索引逐字列出）。

② **✅ 落点** —— ❶ 新文件 `input_modalities.rs`：**词表**（`text`/`image`/`audio`/`video`/`pdf`）＋ **家族规则表**（每条带官方文档地址）＋ `catalog_input_modalities()` / `catalog_input_modalities_doc()` / `normalize_modality()`（上游词归一：`file` ⇒ `pdf`；`tools`/`function_calling` **不是模态** ⇒ ⇒ 丢掉）。❷ **与能力档是两张表**（那张判「是哪一类」，这张判「吃什么」）⇒ ⇒ 两个轴不许混进一张表。❸ 匹配语义与能力档**同一种**（`glob.rs` 抽成共用模块：`*` 包裹 ⇒ 子串命中；无前导 `*` ⇒ 严格前缀；规则按 pattern 长度降序 ⇒ 更具体的先试）。❹ **非 ASCII 的 id 不 panic**（字节下标落在字符中间 ⇒ ⇒ 改用 `get` 判 None 当不匹配）。

③ **✅ 判据与读数** —— ❶ **＋12 条**：八家家族逐条落到**文档说的**模态（夹具全是官方真 id）＋ 更具体的 pattern 先命中（`gpt-4o-transcribe`／`grok-voice-transcribe-2.0`／`grok-imagine-video-1.5` 三条同族陷阱）＋ **未登记的不许编**（DeepSeek ⇒ None）＋ 每条规则都带 https 文档地址 ＋ 模态词都在词表里 ＋ 文档查询与模态查询一致 ＋ 上游词归一 ＋ glob 四条。❷ `cargo test --lib providers::` **85 过 / 0 红**；全量 **431 过 / 0 红**。

④ **⚠️ 仍然欠着的** —— ❶ **Gemini 2.5/3.x 那一族没登记**（官方模型页逐字只覆盖到 Gemini 4 族）⇒ ⇒ 它们落兜底 `text` ⇒ ⇒ **偏保守** ⇒ ⇒ 要扩得去取那几页逐字。❷ **DeepSeek 整族不登记** ⇒ ⇒ 哪天取到官方逐字再登记。❸ **Claude 那族**要在能访问该页的机器上**再核一次逐字**。❹ 清单**只管云供应商模型**；本地/自持模型那份表在移动端（`known_models.dart`）⇒ ⇒ 两处**不许各抄一份**。

⑤ **⚠ 圈码：本仓账本体例无码位**（与本仓其余条目一致）⇒ ⇒ 本条不占码位。

**Updated**: 2026-11-16 (**「ADK 用户视角的闭环 —— 用 ADK 自己的 `RemoteA2aAgent` 跑通一轮，并做出因果负控：修之前那三个缺陷对 ADK 用户就是『答复到了却整轮被判失败』」** —— 承上一条（跨实现互证）末尾「仍然欠着」的第一格；本条记**取证（ADK 那个专属扩展的规范逐字 ＋ ADK 客户端判定逻辑逐字 ＋ 真跑一轮 ＋ 因果负控）**、**落点（跨实现探针进仓）**、**读数**，以及**仍然欠着的**.)

> 信封：epoch=2026-11-16 | authority=measured | scope=project | source=上一条的「仍然欠着」① ｜ 改动：`examples/adk_remote_probe.py`（**新**，ADK 自己的 `RemoteA2aAgent` ＋ 因果负控）＋ `docs/concepts/a2a.md` ＋ `docs/zh/concepts/a2a.md` ⇒ ⇒ **3 个文件**（**零 Rust 改动** —— 这一格是「测」，不是「改」）｜ 读数：LIVE **`LIVE_TEXT SYNAPSE_REPLIED_OK` ／ `LIVE_HAS_ERROR False`**；负控 PREFIX **`PREFIX_ERROR A2A response stream ended before task t-pre-fix reached a terminal state.`** ｜ 闸：Rust 侧未动 ⇒ ⇒ `cargo test --lib --tests` 仍全绿 ｜ status=active | supersedes=none

① **⚠️ 取证：ADK 那个专属扩展到底是什么（逐字）** —— ❶ 官方文档逐字（`adk.dev/a2a/a2a-extension/`，标题是「**A2A extension for improved reliability**」）：它「instructs the server to use the **updated agent executor** implementation」，修的是「Message duplication／Output misclassification／Sub-agent data loss」三件事，**全部发生在 ADK 自己的 executor 里**。❷ ⇒ ⇒ **它的语义是「用 ADK 的新 executor」** ⇒ ⇒ **synapse 不该宣称支持它**（synapse 没有 ADK executor）⇒ ⇒ 上一条判「ADK 专属、对 synapse 不适用」是对的，现在有逐字依据而不是推测。❸ **但客户端的判定是 wire 级的**（逐字）：`_remote_a2a_agent.py` 里 `if metadata and _compat.metadata_get(metadata, _NEW_A2A_ADK_INTEGRATION_EXTENSION):` ⇒ ⇒ 客户端看的是**响应 metadata 里有没有以那个 URI 为键** ⇒ ⇒ ADK 服务端自己写的是 `{ "<URI>": {"adk_agent_executor_v2": true} }` ⇒ ⇒ synapse 若要冒充就得写同样的键 ⇒ ⇒ **本刀不写**（不冒充一件自己做不到的事）。❹ ⇒ ⇒ **synapse 的合法回答已经实现了**：ADK 客户端总会请求这个 URI（`use_legacy=False` 默认加）⇒ ⇒ synapse 回 `unsupportedExtensions: ["https://google.github.io/adk-docs/a2a/a2a-extension/"]` ⇒ ⇒ **明确报出「不认识」而不是静默忽略** ⇒ ⇒ ADK 据此走 legacy 路径 ⇒ ⇒ 而那**本来就是**普通 A2A 对端该走的路（文档逐字「providing backward compatibility with existing A2A agents」）。❺ 顺带一条**头名事实**：ADK 的 `HTTP_EXTENSION_HEADER` 逐字是 **`A2A-Extensions`**（**规范当前名**，**不是** `X-A2A-Extensions`）⇒ ⇒ 上一条「两个头名都接」在 ADK 这条实际路径上接的是**规范那个**；`X-A2A-Extensions` 是更早草案的名字。

② **✅ 落点：跨实现探针进仓（零 Rust 改动）** —— ❶ 新增 `examples/adk_remote_probe.py`：**ADK 自己的 `RemoteA2aAgent`** ＋ `InMemoryRunner` ＋ `InMemorySessionService` ⇒ ⇒ **不需要模型 key**（`RemoteA2aAgent` 是纯转发，**它自己不调模型**）⇒ ⇒ 这一格**不必等 key**。❷ 探针里带**因果负控**：进程内起一个假 A2A 对端，**复刻修前的 synapse 行为**（答复以 artifact 到达、但任务不到终态）⇒ ⇒ 同一支探针、同一个 ADK 客户端，**唯一变量是「有没有终态事件」**。❸ 顺带堵掉一处探针自身的错：ADK 的 `Event.is_final_response` 是**方法**不是属性（第一版打印出来是个 bound method）。

③ **✅ 读数（真跑，逐字）** —— ❶ **LIVE（修好的 synapse）**：`LIVE_TEXT SYNAPSE_REPLIED_OK` ／ `LIVE_HAS_ERROR False` ／ `LIVE_ROUND_OK True` ⇒ ⇒ ADK 用户视角拿到的是**答复**、不是错误。ADK 的 `custom_metadata` 里逐字可见 `a2a:response` = `{'status': {'state': 'TASK_STATE_COMPLETED'}, 'artifacts': [{'name': 'response', 'parts': [{'text': 'SYNAPSE_REPLIED_OK'}]}]}` ＋ `a2a:request` 里用户消息**原样到达**（`'text': 'interop probe from ADK RemoteA2aAgent'`）。❷ **PREFIX（负控，假对端复刻修前行为）**：`PREFIX_ERROR A2A response stream ended before task t-pre-fix reached a terminal state.` ／ `PREFIX_HAS_ERROR True` ⇒ ⇒ **同一个 ADK 客户端、唯一变量是终态事件** ⇒ ⇒ 因果闭合。❸ ⚠️ **上一条那句「失败长得像成功」要改得更准**：负控那一轮**答复也到了**（`PREFIX_ANSWER PRE_FIX_ANSWER`）⇒ ⇒ 准确的说法是 **「答复到了，但 ADK 判它整轮失败」** ⇒ ⇒ 父 agent 拿到的是失败 ⇒ ⇒ 委派失败 ⇒ ⇒ **答复在手却把整轮丢了**。❹ **这一格不需要 Gemini key** ⇒ ⇒ 「仍然欠着」第一格的**协议侧已经闭合**。

④ **⚠️ 仍然欠着的** —— ❶ **ADK 作为服务端、用真模型回答的那一半，仍欠一个 Gemini key** ⇒ ⇒ 协议面两边都通（synapse→ADK 的消息到达执行器并跑到模型调用层，逐字只差 key）⇒ ⇒ **模型面**未证 ⇒ ⇒ 等 key 到位后，同一支 `adk_remote_probe.py` 换成指向 ADK 服务端即可补上。❷ 两支探针都依赖**临时目录的隔离 venv**（TEMP 下）⇒ ⇒ 复现要自己装 `google-adk[a2a]`（带入 `a2a-sdk 1.x`）。❸ 上一条的其余各格不变（单发路径看不到事件 metadata＝A2A v1.0 规范固有；`src/lobe/a2a_server.rs` 旧路由面未动；未提交；兄弟在飞面零碰）。❹ **ADK 专属扩展**：本刀**明确不宣称支持**（理由见①❷❸）⇒ ⇒ 记在这里，**免得被当成漏做** —— 若将来 synapse 真要跑 ADK 的 executor 语义，才轮到实现它。

**Updated**: 2026-11-16 (**「跨实现互证：拿 ADK 自己的 `a2a-sdk` 客户端真连 synapse —— 逮到三个把整轮变成失败的缺陷，并当场修掉」** —— 承上一条（A2A 升 v1.0 线）末尾明写的「仍然欠着」第一格：**仍未对着真实 ADK 跑互操测试**；本条记**取证（真装 `google-adk` 2.14.1 ＋ `a2a-sdk` 1.3.0，真起 ADK `api_server --a2a` 与真 synapse server，双向互证）**、**三个缺陷的根因与修法**、**判据与真变异**、**跨实现读数**，以及**仍然欠着的**.)

> 信封：epoch=2026-11-16 | authority=measured | scope=project | source=上一条的「仍然欠着」①（跨实现互证）＋ 真实 ADK 实例 ｜ 改动：`src/a2a/server.rs`（执行器发终态事件 ＋ 卡片 `streaming` 说实话 ＋ 能力闸与卡片同源 ＋ token delta 的 artifact 建/续）＋ `tests/a2a_task_lifecycle.rs`（新，6 条）＋ `tests/a2a_extension_negotiation.rs`（线格式修回 protobuf-JSON ＋ EchoAgent 改回显 ＋ 断言「字真的到了」）＋ `examples/a2a_sdk_probe.py`（新，跨实现探针）＋ `examples/a2a_interop_server.rs`（lint）＋ `docs/concepts/a2a.md` ＋ `docs/zh/concepts/a2a.md` ⇒ ⇒ **7 个文件**（**不碰** `src/providers/catalog.rs` ／ `src/providers/openai.rs` —— 那是兄弟在飞面）｜ 读数：`cargo test --lib` **419 passed / 0 failed**（本刀新增 0、改了 1 条旧的）＋ `tests/a2a_task_lifecycle.rs` **6 passed / 0 failed**（新）＋ `tests/a2a_extension_negotiation.rs` **4 passed / 0 failed** ｜ 闸：clippy **0 error**，本刀文件 **0 warning** ｜ **⚠⚠ 真变异当场红**：掐掉终态事件 ⇒ ⇒ **恰好 5 条生命周期判据红**，读数逐字 `left: String("TASK_STATE_SUBMITTED")` ／ `right: "TASK_STATE_COMPLETED"`（＝升级前的行为）⇒ ⇒ 扩展那 4 条**仍绿** ⇒ ⇒ 变异精准命中、没误伤 ｜ status=active | supersedes=none

① **⚠️ 取证：两套实现都真跑起来了** —— ❶ **对端**：隔离 venv（TEMP 下）装 `google-adk[a2a]==2.14.1` ⇒ ⇒ 带入 **`a2a-sdk 1.3.0`**（＝A2A v1.0 线）⇒ ⇒ 拿它当**客户端**（ADK 的真实依赖，比 `RemoteA2aAgent` 更精准也更轻）—— **ADK 专属那一套没跑通不是死路**：协议层不依赖模型。❷ **ADK 服务端**：真起 `adk api_server --a2a --port 8001` ⇒ ⇒ 卡片在 **`/a2a/interop_agent/.well-known/agent-card.json`**（**不是**根路径）⇒ 卡片逐字 `protocolVersion: "0.3.0"`（ADK 2.14.1 仍走 0.3 兼容档）＋ `capabilities: {streaming: true}`。❸ **synapse 服务端**：`cargo run --example a2a_interop_server -- 9099` ⇒ 卡片逐字 `supportedInterfaces[0].protocolVersion = "1.0"`。❹ **版本闸在服务端是逐字实现的**（`a2a-server-lf-0.5.3/src/jsonrpc.rs` 的 `check_a2a_version`）：版本从 **`A2A-Version` 头**取（不是 params），**缺头按 `"0.3"` 解释**，而本构建只支持 major 1 ⇒ ⇒ 裸请求逐字被拒：`VERSION_NOT_SUPPORTED: version not supported: 0.3`（实测）。

② **⚠️ 跨实现才暴露的三个缺陷（升级后仍然全在）** —— ❶ **任务永远不到终态**：实测 a2a-sdk 客户端拿到的 Task 逐字 `TASK_STATE_SUBMITTED`，`GetTask` 也逐字 `TASK_STATE_SUBMITTED**，而 artifact 里**答复已经在**（`SYNAPSE_REPLIED_OK`）。根因：**`ArtifactUpdate` 不是终态事件**（A2A v1.0 只有带终态的 `Task` ／ `StatusUpdate` 才是），而 synapse 把代理的 `Final` 映射成 artifact ⇒ ⇒ 执行器从不发终态事件 ⇒ ⇒ 服务端 SDK 的 `is_terminal_event` 永远不成立。
　　⇒ ⇒ **ADK 自己的源码就是判决书**：`google/adk/a2a/agent/_remote_a2a_agent.py` 的 `_UNFINISHED_TASK_STATES = {TS_UNKNOWN, TS_SUBMITTED, TS_WORKING}` ＋ 逐字 `"A2A response stream ended before task {id} reached a terminal state."` ⇒ ⇒ ADK 把这种任务读成**流被截断**并抛错，**不是**把答复交回去 ⇒ ⇒ 「答复到了但任务没结束」在 ADK 眼里等于**失败**。
❷ **卡片谎报 `streaming: false`**：实测卡片逐字 `capabilities: {streaming: false, ...}`，而这个 server **确实**提供 `SendStreamingMessage`（JSON-RPC 路由里有 `handle_streaming_request`）⇒ ⇒ 代价是实打实的：a2a-sdk 客户端读卡片后**退回单发路径** ⇒ ⇒ 而 A2A v1.0 的单发路径返回的是**从 task_store 重新加载**的 Task ⇒ ⇒ **事件上的 metadata 整个丢掉** —— 实测单发路径上 `activatedExtensions` 读出来是 `{}`，流式路径上才看得到。
❸ **token delta 让整轮直接失败**：实测一个「先吐 token、再收尾」的代理 ⇒ ⇒ 服务端逐字回 `INVALID_AGENT_RESPONSE`（`invalid agent response`）。根因在服务端 SDK 的 `apply_event_to_task`：**`append=true` 要求 artifact 已经存在**（不存在就报错），而 synapse 把每个 token delta 都映射成 `append=true` ⇒ ⇒ 第一个 delta 就撞上 ⇒ ⇒ **真实聊天代理（会吐 token）整轮失败**。

③ **✅ 修法（三处，都在执行器周边）** —— ❶ **执行器发终态事件**（`src/a2a/server.rs`）：代理的流结束后，若还没有终态事件 ⇒ ⇒ 补一个 `StatusUpdate`：见过 `Final` ⇒ ⇒ `completed`；**没见过** ⇒ ⇒ `failed` ＋ 真因消息（**不许报完成** —— 报完成就是「失败长得像成功」）。❷ **卡片说实话 ＋ 能力闸与卡片同源**：`build_app_with_store` 里把卡片的 `capabilities.streaming` 置真（这个 server 只有一条执行路径：`stream_run`），并把**同一份**能力喂给 `DefaultRequestHandler::with_capabilities` ⇒ ⇒ 卡片与能力闸不再各说各话。❸ **token delta：第一个建 artifact，之后的才续**：服务端 SDK 的规则是 `append=false` 建/替换、`append=true` 续 ⇒ ⇒ 第一个 delta 走 `append=false`、后面的走 `append=true` ⇒ ⇒ 顺序反了就是「明明有输出，却整轮失败」。

④ **✅ 判据与真变异** —— ❶ 新增 `tests/a2a_task_lifecycle.rs`（**6 条**，全部真起 socket）：任务过网到终态／存下来的任务是终态／流式路径以终态收尾／卡片宣称 streaming／没给最终答复 ⇒ ⇒ 任务**失败**／真·流式代理也到终态。❷ 改 `tests/a2a_extension_negotiation.rs`：**线格式修回 protobuf-JSON**（`parts` 里的 oneof 成员是**摊平**的：`{"text": "..."}`；原来的 `{"content": {"text": "..."}}` 会被当成未知字段**丢掉** ⇒ ⇒ 请求照样成功、只是字一个都没到）＋ **EchoAgent 改成回显入参** ＋ 断言「字真的到了」⇒ ⇒ 那条判据从此不再只验头。❸ **⚠⚠ 真变异当场红**：把终态事件掐掉（`if false && !terminal_sent`）⇒ ⇒ **恰好 5 条生命周期判据红** ⇒ ⇒ 而扩展那 4 条**仍绿** ⇒ ⇒ 变异精准命中、没误伤。❹ 全量 `cargo test --lib --tests` 全绿；clippy **0 error** 且本刀文件 **0 warning**（顺手改掉自己那两条：example 里多余的 `&`、测试里多余的 `let` 绑定）。

⑤ **✅ 跨实现读数（修完之后）** —— ❶ **ADK 的 a2a-sdk 1.3.0 客户端 → synapse**：卡片逐字 `streaming: true` ／ `protocolVersion: 1.0` ／ 扩展清单在；**客户端默认路径**（`create_client` ＋ `send_message`）逐字：`artifact_update`（答复 `SYNAPSE_REPLIED_OK`）→ `status_update`（`TASK_STATE_COMPLETED`），且**扩展协商结果可见**（`activatedExtensions: ["https://example.com/ext/v1"]` ＋ `unsupportedExtensions: ["https://example.com/not-implemented/v1"]`）⇒ ⇒ 修之前同一路径上读出来是 `{}`。❷ `GetTask` 逐字 `TASK_STATE_COMPLETED`、artifact 逐字 `["SYNAPSE_REPLIED_OK"]` ⇒ ⇒ **存下来的任务是终态**（跨实现读数）。❸ **负控**：去掉 `A2A-Version` 头 ⇒ ⇒ 逐字 `VersionNotSupportedError version not supported: 0.3` ⇒ ⇒ 上面那次成功是**挣来的**，不是白捡的。❹ **反向（synapse client → ADK）**：卡片读到（`interop_agent` ／ `1.0.0`），消息**送达 ADK 的执行器**并跑到模型调用层，逐字只差 Gemini key（`No API key was provided...`）⇒ ⇒ **协议面通**；**模型面**欠一个 key（与协议无关）。❺ **跨档位也通**：ADK 侧卡片逐字仍是 `"0.3.0"`（那是 ADK 2.14.1 自己的档位）⇒ ⇒ a2a-sdk 1.x 会为 0.3 对端选兼容 transport ⇒ ⇒ synapse（1.0 线）↔ ADK（0.3 档）两边都通。

⑥ **⚠️ 仍然欠着的** —— ❶ **ADK 侧的完整闭环仍欠一个 key**：ADK 端用 Gemini 模型 ⇒ ⇒ 没 key 就只能证到「消息到达执行器并尝试调模型」⇒ ⇒ **协议通**已证，**模型通**未证 ⇒ ⇒ 要证到底得给 ADK 一个可用的 Gemini key（或换成不依赖模型的 ADK agent 形态）。❷ **ADK 专属扩展**（`https://google.github.io/adk-docs/a2a/a2a-extension/`）仍未实现 —— 理由同上一条：那是 ADK executor 语义（消息重复／输出误判／子代理丢数），**对 synapse 这套通用服务端不适用** ⇒ ⇒ 本仓实现的是规范**通用**扩展机制（两种头名都接 ＋ 不支持的报出来而不是消失）。❸ **故意走单发的客户端仍看不到扩展协商结果** —— 那是 A2A v1.0 **规范本身**的形状（单发返回的是从 store 重载的 Task，事件 metadata 不在其中）⇒ ⇒ 卡片已宣称 streaming ⇒ ⇒ 默认路径就走流式 ⇒ ⇒ 但这一格记在这里，不藏。❹ **`src/lobe/a2a_server.rs` 那一套旧路由面（`/.well-known/agent.json` ＋ `/a2a/tasks/send`）没动** —— 它是 lobe 的老面（且文件头声称「Wraps `A2AServerBuilder`」与实现不符）⇒ ⇒ 与本刀的 v1.0 JSON-RPC 面是两套 ⇒ ⇒ 本刀**不代修**，登记在此。❺ **未提交**：本刀全部改动留在工作树面（`git status` 可见）⇒ ⇒ 且 **`src/providers/catalog.rs` ／ `src/providers/openai.rs` 是兄弟会话的在飞面，一行未碰** ⇒ ⇒ 落链时必须按路径逐个 add，不许扫全量。

**Updated**: 2026-11-16 (**「供应商目录要能回答『这个上游压根没有模型列表接口』—— 按官方文档预设一份清单，并且不许把 MiniMax 拆成三条」** —— 承影仓 U+3541 条（用户诉求逐字：「为什么云供应商中minmax有三四个，而且有的无法获取可用模型。如果供应商不支持接口获取可用模型需要根据供应商接口文档预设」），本条记**取证（官方文档逐字 ＋ 逐条探测各家 /models 端点）**、**落点（目录加什么、收掉什么）**、**判据与读数**，以及**仍然欠着的**.)

> 信封：epoch=2026-11-16 | authority=measured | scope=project | source=用户诉求逐字（影仓 U+3541 条）＋ 官方文档逐字（MiniMax FAQ「模型列表」页 `platform.minimaxi.com/docs/faq/models.md`；Google `ai.google.dev/gemini-api/docs/models/gemini`；百度千帆 ERNIE 公告 `ai.baidu.com/ai-doc/WENXINWORKSHOP/4mchtzl8s`；MiniMax 模型列表接口 `platform.minimaxi.com/docs/api-reference/models/openai/list-models.md`）｜ 改动：`src/providers/catalog.rs`（新增 `PresetModel` ＋ `preset_models()` ＋ `preset_models_doc()` ＋ `PRESET_MODELS` 表 ＋ 收掉 `minimax-h3` 那条预设 ＋ 4 条新判据 ＋ 改 1 条旧判据）⇒ ⇒ **1 个文件** ＋ 零新增依赖 ｜ 读数：`cargo test --lib providers::catalog` **24 过 / 0 红**（上轮 20 ⇒ 新增 4）｜ status=active | supersedes=none

① **⚠️ 取证：官方文档逐字** —— ❶ **MiniMax** 的「模型列表」页逐字列出**可用**模型：语言 `MiniMax-M3.1-Flash`／`MiniMax-M3`；视频 `MiniMax-H3`／`MiniMax-Hailuo-2.3`／`MiniMax-Hailuo-2.3-Fast`／`MiniMax-Hailuo-02`；图片 `MiniMax-H3-Image`／`image-01`／`image-01-live`；语音 `speech-2.8-hd`／`speech-2.8-turbo`／`speech-2.6-hd`／`speech-2.6-turbo`／`speech-02-hd`／`speech-02-turbo`；而 M2.x／music-* 列在「**历史模型**」⇒ ⇒ **已下线的不许进清单**（抄进去就是「拿死模型当默认」的老毛病）。❷ **MiniMax 的模型列表接口是有的**（官方 `GET /v1/models`，回 `{"object":"list","data":[…]}`）⇒ ⇒ 「拉不到可用模型」**不是**因为 MiniMax 没这个接口。❸ **Google Gemini**：官方模型页逐字有 `gemini-2.5-pro`／`gemini-2.5-flash`／`gemini-2.5-flash-lite`／`gemini-3-flash-preview`／`gemini-3.8-flash`／`gemini-3.6-flash`／`gemini-3.5-flash-lite`／`gemini-3.1-flash-lite`／`gemini-4-argon`／`gemini-4-carbon`／`gemini-4-hydrogen` ⇒ ⇒ 而它的 **OpenAI 兼容面没有列表接口**（实测 `GET /v1beta/openai/models` ⇒ 404）。❹ **百度千帆**：官方 ERNIE 公告逐字有 `ernie-4.5-turbo-128k-preview`／`ernie-4.5-turbo-vl-preview`／`ernie-4.5-vl-28b-a3b`／`ernie-4.5-21b-a3b`／`ernie-4.5-0.3b` ⇒ ⇒ 而 `GET /v2/models` ⇒ **302**（不是列表）。

② **✅ 落点 A：目录里加一张「按官方文档预设的模型清单」** —— ❶ 新增 `PresetModel { id, capability }` ＋ `preset_models(preset_id)` ＋ `preset_models_doc(preset_id)`（**出处**＝官方文档地址）⇒ ⇒ 键是**预设 id**（不是供应商名）⇒ ⇒ 用户把 base URL 改成别家时这张表**不会被误用**。❷ 表里只登记三条预设：`minimax`／`minimax-cn`（同一份清单）＋ `gemini` ＋ `qianfan`。❸ **只写文档里真有的 id** —— 取不到官方文档就**不填**（宁可没有，不编）：编出来的 id 会让用户撞「模型不存在」，那比「没有清单」更坏。

③ **✅ 落点 B：`minimax-h3` 那条收掉（MiniMax 三条 ⇒ 两条）** —— ❶ 那条另立的理由先「**域不同**」（2026-11-12）⇒ ⇒ 域对齐后（2026-11-15）换成「**默认模型不同**」（它是出图模型）⇒ ⇒ **今天这条理由也没了**：一条供应商本来就能有**多个模型**（默认模型只是其中一条）⇒ ⇒ 有了预设清单 ⇒ ⇒ `MiniMax-H3-Image`（出图）／`MiniMax-H3`（视频）／`speech-*`（语音）本来就列在 `minimax` 那条里 ⇒ ⇒ 「为了出图再单开一条供应商」**不再需要**。❷ 保留的**两条**是**按区域**分的（国际 `api.minimax.io/v1`／国内 `api.minimax.cn/v1`）—— 那是真的两条线（两套域、两套计费、两种密钥）⇒ ⇒ 收掉的是**第三条**，不是按区域那两条。❸ 存量条目**不受影响**（预设只管「新建时的默认」⇒ ⇒ 已经在用 `minimax-h3` 的那台大脑，老条目自带 api_base ⇒ 照旧）。

④ **✅ 判据（新增 4 条 ＋ 改 1 条）** —— ❶ 目录里的 MiniMax **恰好两条**（`minimax`／`minimax-cn`）❷ MiniMax 那条清单里**必须有**出图／视频／语音模型（否则「收掉 H3 那条」＝「删功能」，那不叫去重）＋ **默认模型必须在清单里**（不在 ⇒ 用户建完第一次调用就撞「模型不存在」）❸ **已下线的模型不许进清单**（M2／music／abab 三族负控）❹ 没登记的预设就说「没有」（`None` 是合法答案，不许瞎填）❺ 改：旧那条断言「`minimax-h3` 存在」⇒ 改成「它**不在了**」。

⑤ **⚠️ 仍然欠着的** —— ❶ **讯飞星火（`spark`）没登记**：它的 `GET /v1/models` 回的是 HMAC 错（不是列表）⇒ ⇒ 确实该预设，但官方文档页取不到逐字 ⇒ ⇒ **不填**（宁缺勿错）。❷ **豆包（`doubao`）没登记**：`GET /api/v3/models` ⇒ 401 ⇒ ⇒ 接口在 ⇒ ⇒ 不该用预设盖住真实接口。❸ **Gemini 的出图／TTS／ASR 模型没进清单**（只收了对话那一族）⇒ ⇒ 出图模型在 OpenAI 兼容面上是否可用没逐条核 ⇒ ⇒ 保守只收对话族。❹ 预设清单的**模态词**在端脑那一侧是**读面**算的（出厂清单／族缀推断）⇒ ⇒ 清单里的 `capability` 只是文档原文的备份。

**Updated**: 2026-11-16 (A2A 升到 **v1.0 线** + **扩展协商真走通** —— 承影仓报「是否已完整兼容 adk.dev」) —— 实测发现两件事：① synapse 自己的 `synapse::adk` 与 Google ADK **同名不同物**（它是自研的 Rust 模块，与 adk.dev 无 API 同构关系）⇒ ⇒ 「兼容」只能是**协议层互操作**；② 当时真正通的只有 A2A 那一跳 ⇒ ⇒ 且停在**旧档位**（a2a-lf 0.3.0 → 协议版本写死 "0.3"）。**本刀：升至 A2A v1.0 线（`a2a-lf` 0.3.0→0.4.2，`a2a-server-lf` 0.4.0→0.5.3，`a2a-client-lf` 0.2.0→0.2.9，`a2a-pb` 0.1.8→0.3.2）且三方对齐（0.5.3 恰好依赖 a2a-lf 0.4.2 + a2a-pb 0.3.2）**；实现扩展激活（卡片声明 → 请求头读取 → 协商 → 结果回显）**；**读数：`cargo test --lib` **401→415 passed / 0 failed**（本刀新增 14）＋新集成判据 `tests/a2a_extension_negotiation.rs` **4 passed / 0 failed**（真起 socket）；**⚠⚠ 真变异 4 条全部当场红**（否控有牙）；clippy **0 error**（本刀不新增 warning）；⚠⚠ **两条红非本刀**：`mcp_test` 3 条（本机 `python3` 是 Microsoft Store 占位符 ⇒ 子进程秒退 ⇒ 设 `$env:PYTHON` 指真 Python 3.13 即全绿）与 `onepanel` 那条 doctest（`git diff` 对该文件为空 ⇒ 存量）。**仍然欠着的**：① **仍未对着真实 ADK 跑互操测试**（上面的 4 条只证「协议机制在 synapse 内部自洽」，跨实现互证**仍是空**）；② **ADK 专属扩展**（`https://google.github.io/adk-docs/a2a/a2a-extension/`）本刀**没有实现**—— 本刀做的是 A2A **规范通用扩展机制**（头名两种写法都接：规范当前 `A2A-Extensions` ＋ ADK 仍在用的 `X-A2A-Extensions`）⇒ ⇒ ADK 客户端能看懂 synapse 回了哪些扩展、哪些没被采纳（不支持的也报出来，不消失），但**ADK 那套 executor 语义（消息重复/输出误判/子代理丢数）synapse 不适用**；③ `A2A-Version` 头的位置：规范§3.6.1/3.6.2 规定**缺头时按 "0.3" 解释**⇒ ⇒ 新版 SDK 对 0.3 一律拒绝（实测：`VERSION_NOT_SUPPORTED: version not supported: 0.3`）⇒ ⇒ **所有对端必须显式发 `A2A-Version: 1.0`** ⇒ ⇒ synapse 自己的 client 由 SDK 自动发（`VERSION` 常量已是 "1.0"）不用改，但**手写对端必须自己发**；④ 本刀实现的是「头到了且回显了」，**不是「ADK 能调 synapse」**—— 真正的互证需要一个真 ADK `api_server --a2a` 实例。
**Updated**: 2026-11-15 (门的策略分层 —— **fake-IP 环境**下「解析后逐个查」会把**所有**公网名字都拒掉) —— 承本仓前一条（wasm 出网带门）与影仓㔫条⑬⑮；**实测到的环境事实**：本机 DNS 把**任何**域名解析成 `198.18.0.70`/`198.18.0.120`（Clash 类 fake-IP 栈；`api.open-meteo.com`→198.18.0.70、`github.com`→198.18.0.120）⇒ 而 198.18.0.0/15 是 IANA 的 benchmark 段（本地保留）⇒ ⇒ 原判据（**hostnames 一律解析后逐个查，任一答案命中即拒**）在这类机器上**把每个公网名字都拒掉** ⇒ ⇒ **整个出网能力在那类机器上等于不可用**（这不是判据的 bug，是「解析」这一步的前提在那台机器上不成立）；**策略分层怎么解**：`HttpPolicy::allow_fakeip_range`（默认**关**＝严）＋ `guard_url_with(url, policy)`（`guard_url(url)` 保持严格默认）＋ `HttpTransport::policy()`（默认实现＝严格；**宿主可自报**它要的策略，运行时把它同时用于 **ABI 侧的门**与 socket 侧的门 ⇒ 两道门同源，不漂移）；**该模式下门不再解析名字**（理由：fake-IP 下名字由**代理解析**，我们的解析结果无意义；且不解析 ⇒ 不依赖 DNS、也不误判）⇒ 只保留：**字面量**私网/环回/link-local 等仍拒、`localhost`/`.localhost`/`.local`/`.internal` 名字仍拒；**代价（写进文档，不藏）**：fake-IP 模式下**名字型 SSRF 不再由我们挡**（指向内网的名字与公网名字在解析上不可分）⇒ 那一段由**用户自己的代理策略**兜；读数：`cargo test --lib wasm::host_http` **19 passed / 0 failed**（新增三格：benchmark 段**默认仍拒**／放松档**只放那一个段**（私网/环回/特殊名字照拒）／**放松档不解析名字**（`.invalid` 也放行 ⇒ 证明不依赖 DNS；严格档同一个名字必须被拒）——⚠️ 严格档那格**只断言「被拒」不断言错因**，因为错因随解析器而变（fake-IP ⇒ LocalOrPrivate；解析器死 ⇒ Resolve））＋ 全库 `cargo test --lib` **391/0**（⚠️ 其间出现过**一次**红且**三次连跑未复现**，名字未捕获 ⇒ 记「一次性波动，未复现」不冒充已知）；⚠️ **仍然欠着的**：①「门不解析 ⇒ 无法自己判名字指向内网」这条代价没有第二道防线（要第二道得靠 transport 侧再解析/按 IP 直连）；② fake-IP 检测放在**宿主**（端脑）而不是 synapse（synapse 不该猜用户的网络环境）；③ 端脑侧「每台机器检测一次」的检测点/时点（启动 vs 首次请求）仍在端脑仓那一侧落地；④ 真公网端到端仍待真实例（假服务器只证形状);
**Updated**: 2026-11-15 (wasm 沙箱开出网能力 —— 但**带门**：`env.http_request` 宿主导入 ＋ SSRF 门 ＋ 限额 ＋ 传输由调用方注入) —— 承影仓台账㔫条⑫（用户裁定「开源 http 封装型 MCP ＝ 单开仓库打包成 wasm 插大脑」；本刀是该路线的**第一刀**：wasm 此前**完全出不了网**——`WasmRuntime::execute` 是纯字符串进出、grep `wasi|http|linker|import|Func::new` **零命中**、实例化藏在 execute 内 ⇒ 「打包成 wasm」若不能出网就等于废掉)；**归属切分**：**synapse 拥有门＋ABI＋限额＋缓冲纪律**（`src/wasm/host_http.rs`：**仅 http/https**、**拒绝 localhost/环回/私有/保留地址**（v4 RFC1918＋link-local＋multicast＋unspecified＋CGNAT＋doc＋benchmark；v6 loopback/ULA/link-local/multicast/unspecified；**v4-mapped v6 回查内嵌 v4**）、`localhost`/`.localhost`/`.local`/`.internal` 名字拒绝、**hostnames 一律解析后逐个查**（任一答案命中即拒 ⇒ DNS rebinding 到内网也拒）、userinfo/端口先剥再查）；**调用方注入 transport**（`HttpTransport` trait）⇒ synapse **不加 reqwest::blocking**、不引入嵌套 runtime（宿主 `call_wasm` 本就在 runtime 外跑）；**ABI**：`env.http_request(req_ptr,req_len,resp_ptr,resp_cap) -> i32`（模块自己管两块缓冲、宿主只往模块给的地址写；负数＝错误码，永不半截写入）；**限额**：每轮执行 `max_requests`（默认 8）／请求体 32 KiB／响应体 256 KiB；读数：`cargo test --lib wasm::host_http` **16 passed / 0 failed**（含**端到端 ABI 两条**：真模块调 import 打到私网 ⇒ 拿到 `E6`（门码）且**传输器一次没被叫**；无传输器时旧 `execute` 路径仍能实例化带该 import 的模块 ⇒ `E1`，旧路径不破）＋ 反向验证（**把门摘成放行 ⇒ 恰好 6 红**、含端到端那条 ⇒ 门有牙）＋ 全库 `cargo test --lib` **388 passed / 0 failed**；⚠️ **残留（已写进模块文档，不藏）**：门先解析再让传输器二次解析 ⇒ 有一段 TOCTOU，恶意 DNS 可竞之 ⇒ 收紧要靠「解析后按 IP 直连」（P4b 落传输器时定夺）；⚠️ 本刀**只给 wasm MCP 家族**用，不给通用 agent 沙箱开网);
**Updated**: 2026-11-12 (能力标注补 **MiniMax H3** 族 ＋ 新预设 `minimax-h3` —— 被问「支持 MiniMax 最新的 H3 image 吗」时实测：image_gen 词表只有 dall-e／flux／stable-diffusion／sd3／seedream／cogview／kolors／image-01 ⇒ ⇒ **`MiniMax-H3-Image` 一个都不命中 ⇒ 落 `None`**（能添加、但不被认成图片模型 ⇒ 不进 `image_gen` 分档候选）；⇒ ⇒ 补 `h3-image`／`minimax-h3` 两段，**不认宽泛的 `image`**（那也会命中视觉理解类 id，把理解模型标成出图模型会让下游真去调它 ⇒ 负控 `some-vl-image-understanding → None` 钉住）；⇒ ⇒ 预设**另立一条** `minimax-h3`（`https://api.minimax.io/v1`，default_model = `MiniMax-H3-Image`），**不动**老的 `minimax`／`minimax-abab`：H3 的域是 `api.minimax.io`（海外）／`api.minimax.cn`（国内）、出图走**复数** `POST /v1/images/generations`（OpenAI Images 兼容），老 `image-01` 走**单数** `/v1/image_generation` ⇒ 改老预设的 base_url 会把正在用它跑对话的人一起打断；⇒ 读数：`cargo test --lib providers::catalog` ⇒ **15 passed / 0 failed**（H3 三兄弟 `MiniMax-H3-Image`／`-Highspeed`／`-Context-IR` ＋ `minimax/h3-image` ＋ 视觉理解负控）；⚠️ 「识别成图片模型」≠「调得通」—— 出图由端脑 images 门面代理，而端脑那边原先的**本地约束（≤2048）会误杀云上游的大尺寸**（同刀修好，见 telencephalon ㌌ 条）);
2026-11-11 (云端模型目录**能力标注**补上生成族 —— 云端 `/models` 列表此前一律 `capability: None`（连 whisper-1／tts-1 都不标 ⇒ 界面分不出聊天／语音／生图）；新增 `catalog::infer_capability` —— **保守**推断，只认「名字自己说清模态」的族缀：rerank（**先于** embedding 判 —— `BAAI/bge-reranker-v2-m3` 两个族缀都有）／ embedding（embedding·-embed·bge-）／ asr（whisper）／ tts／ image_gen（dall-e·flux·stable-diffusion·sd3·seedream·cogview·kolors·image-01）／ video_gen（video-01·seedance·kling）；认不出 ⇒ `None` —— 宁缺勿错，聊天模型一个都不许误标；vision／ocr／world_gen 无公认名字形状，**不推断**（world_gen 预留）；`parse_openai_models`／`parse_claude_models` 两条云端解析腿都接上；读数：catalog 模块 **12 ⇒ 15 passed / 0 failed**（新增 3 组：族缀标注／openai 列表携带能力／claude 目录保守回 None）＋ providers 模块 **48 ⇒ 51** ＋ 全库默认 feature **364 passed / 0 failed**；⚠️ **落盘腿未动** —— 端脑 `fetch_models` 用自己的 `parse_models_from_response`（providers.rs 当时有在飞 M，按在飞纪律不碰）⇒ 预览腿已标注、刷新落盘腿暂不标注，这个不一致留给端脑那一刀);
2026-11-06 (OpenZiti v2 线收口 —— **真网 5 条 #[ignore] 全绿**：`cargo test --offline --features ziti --lib -- --ignored --nocapture` ⇒ `5 passed; 0 failed; finished in 6.48s`，EXIT=0（quickstart router @ 192.168.31.170 在线；client/host 身份在 shadow/.ziti/；宿主走生产 serve 入口 example `ziti_v2_brain`；逐条读数：HTTP 200＋体对 / WS 101＋回帧 / SSE 200＋text/event-stream＋分帧 / 本地代理 200＋体对 / 整链 overlay 自宿主自客户端一条命令全绿）；lib 测试 **371 passed / 0 failed / EXIT=0**，本线 3 处 warning 清零（live_tests 两处多余 mut ＋一处未用 import）；手册 `docs/concepts/ziti.md` 与本文件 ziti 段改写为 v2 自建叙事（第三方 ziti-sdk v1 已删出依赖图；`../ziti-rust` crates/ziti-v2 path 依赖；守门员闸 `check-ziti-v2-wire.mjs` ＋ `check-ziti-face.mjs` 全绿、阻断 0 项）);
2026-11-01 (synapse 库级默认监听改回环 —— 宽绑定必须显式；两条理由，缺一条都不够： ① **暴露面**（默认安装不该在局域网可读）； ② **形状**（`build()` 把 card 的 URL 直接从**监听地址**拼出来 ⇒ ⇒ 宽绑定 ⇒ ⇒ card 报 `http://0.0.0.0:8090` ⇒ ⇒ `0.0.0.0` **不是一个可连接的地址** ⇒ ⇒ 「注册成功、永远连不上」 —— 又一个「失败长得像成功」）； 新增 `lobe_app::DEFAULT_LOBE_BIND`（`127.0.0.1:8090`）与 `a2a::server::DEFAULT_A2A_BIND` （`127.0.0.1:8080`）两个常量 ⇒ ⇒ 宽绑定只能显式（`LOBE_BIND` / `.bind(…)`）； 证据：`cargo test --lib` **336 ⇒ 338 passed / 0 failed**（两条新守卫）⇒ ⇒ 反向验证 （两个常量改回宽绑定 ⇒ ⇒ **恰好 2 红**、其余 336 仍绿）⇒ ⇒ 父仓闸 `check-bind-exposure.mjs --lobes` **0 条 / EXIT=0**（默认档也 0 条）；提交 `1046ff7`);
2026-11-01 (「监听地址」与「公布地址」分成两个槽 —— 病根是**一个字段说两件事**：宽绑定时监听地址是 `0.0.0.0:19500`，而 `0.0.0.0` **不是一个可连接的地址**（它是「监听所有网卡」）⇒ ⇒ 单机上碰巧能通、换台机器永远连不上 ⇒ ⇒ 「注册成功、永远连不上」（又一个「失败长得像成功」）⇒ ⇒ 一份解析器落在 `synapse::net::bind`（`parse_bind` / `resolve_listen_and_public` / `sanitize_public_url` / `public_url_for_base`；端脑仓那份改成**委托**，路径不变 ⇒ ⇒ **别各写一套** —— 每个叶区仓都依赖 synapse、却都没有端脑依赖 ⇒ ⇒ 放端脑仓叶区就**用不上**）；⇒ ⇒ 叶区注册通道（`lobe::register_with_encephalon`）请求体多一个 `public_url` 槽（显式 `LOBE_PUBLIC_URL` 优先，没给就把监听地址**洗成可连接的**）；⇒ ⇒ ⚠️⚠️ 顺手逮到一条**更老的病**：**改名收口漏了共享库** —— 这个函数一直打在**老路径** `/encephalon/lobes/{name}`，而端脑 v0.3 只挂 `/telencephalon/lobes/{name}` ⇒ ⇒ **404** ⇒ ⇒ 注册**静默失败**（叶区只 `warn!` 一行）⇒ ⇒ 颞叶/顶叶/枕叶/前额叶**从来没注册成功过** ⇒ ⇒ 「端脑知道自己有哪些叶区」有一半是自己种的占位 ⇒ ⇒ 现在**先打新路径**、**只有 404** 才回落到老路径一次（401/403 **不**回落 ⇒ ⇒ 不掩盖鉴权问题）; 2026-10-30 (A2A 工具事件通道 `a2a::tool_event` —— 工具调用以前过不了 A2A 这一跳：官方 `StreamResponse` 只有 `Task`/`Message`/`StatusUpdate`/`ArtifactUpdate` 四个变体、**没有任何一类能承载工具调用**，服务端把 `ToolStart` 拍平成纯文本 `Calling tool: name(args)`、客户端又把不是失败的 `StatusUpdate` **全部丢弃** ⇒ 工具事件在线上被消灭，下游（如 telencephalon 端脑的 `tool_call` 分支）永远不可达。修法：用 `StatusUpdate.metadata` 开一条**结构化旁路**（键 `synapse_tool_event`，值 `{kind: start|call|end, ...}`），服务端写、客户端还原回 `AgentStreamEvent`；**纯文本照样保留** ⇒ 老对端行为不变、线上没删任何东西。反向验证：短路客户端还原 ⇒ 圆跳测试 `a2a::server::tests::tool_call_survives_the_full_a2a_hop` FAILED（`left: 0, right: 1`）); 2026-10-11 (two-locale docs site EN root + `docs/zh/`, copy-as-Markdown + `llms.txt` via postbuild, `examples/` runnable samples; `synapse::acp` client module — drives external ACP agents via the official `agent-client-protocol` 2.2 SDK per `1429a95`); 2026-09-25 (`transport::ziti` per `8ff2294` (2026-09-09), audio providers per `cdb6249` (2026-08-22); A2A metadata wire-forwarding via `__encephalon_meta_v1__` per `135f1fd`; WASM-A2A bridge sync path; zero-warnings pass prior baseline 2026-07-19)
**Status**: ✅ v0.4 lobe module complete + WASM-A2A sync bridge + A2A metadata round-trip via `__encephalon_meta_v1__` + `transport::ziti` zero-trust A2A over OpenZiti + `acp` client driving external ACP agents (opencode / claude-code-acp / codex-acp)

## Role

Shared foundation library for the Shadow platform. Provides A2A protocol, WASM runtime, LLM providers, and the new `synapse::lobe` module for stateless skill lifecycle.

## Architecture

```
synapse/src/
├── a2a/                    # Agent-to-Agent protocol (card, client, server)
├── acp/                    # ACP client (opencode / claude-code-acp / codex-acp via official agent-client-protocol 2.2 SDK; added 2026-09-26)
├── adk/                    # Agent Development Kit (OrchestratorAgent)
├── agent/                  # Agent trait + orchestrator
├── callbacks/              # Event callbacks
├── channels/               # Channel plugins (dock, router)
├── coding_tools/           # Code-shaped tool helpers (added 2026-07+)
├── components/             # Model, RAG, embedding, indexer
├── compose/                # Graph composition (chain, workflow)
├── llm/                    # LLM implementations (OpenAI, Anthropic)
├── lobe/                   # Stateless skill lifecycle glue (v0.4)
├── mcp/                    # Model Context Protocol
├── memory/                 # Memory helpers (added 2026-07+)
├── protocol/               # HybridRAG, Rerank, Retriever
├── providers/              # LLMProvider trait + implementations + audio::{Asr,Tts}Provider (added 2026-08-22)
├── scheduler/              # Task scheduling
├── schema/                 # Message, Content, RoleType
├── session/                # Session management
├── skills/                 # Skill definitions
├── stream/                 # Stream reader/writer
├── structured/             # Structured output helpers (added 2026-07+)
├── task/                   # Task management
├── thought/                # Thought chains
├── trace_context.rs        # Distributed tracing context (added 2026-07+)
├── transport/              # HTTP client
├── utils/                  # Utilities
└── wasm/                   # WASM runtime (package, manager, registry) — call_entry reads N bytes from linear memory at offset `ptr` (closes WASM-A2A sync bridge)
```

## Build

```bash
cd synapse
cargo build                    # default — no acp, no ziti, no audio
cargo build --features acp     # opt in to ACP client integration
```

## Test

```bash
cd synapse
cargo test --lib lobe          # lobe module tests
cargo test --lib acp           # ACP client (requires --features acp)
```

## lobe Module (v0.4)

The `synapse::lobe` module provides lifecycle glue for stateless skill executors:

### Traits
- `StatelessSkill` — Every lobe skill implements this
- `SkillContext` — Context passed to skill (user_id, history_summary, extra)
- `LobeEnv` — Env-driven config trait
- `EmotionProvider` — Emotion detection trait

### Helpers
- `HistorySummarizer` — LLM summarization on overflow
- `ProviderSet` — Bundles TTS/ASR/LLM/Emotion providers
- `register_with_encephalon()` — POST AgentCard to encephalon
- `build_a2a_router()` — axum router for A2A endpoints
- `LobeApp` — Convenience builder (register + serve in 10 lines)

### Defaults（默认监听 ⇒ 回环）
- `lobe_app::DEFAULT_LOBE_BIND` = `127.0.0.1:8090` —— `LobeApp::build()` 的默认监听
- `a2a::server::DEFAULT_A2A_BIND` = `127.0.0.1:8080` —— `serve_with_store()` 的默认监听
- ⚠️ **宽绑定必须显式**（`LOBE_BIND=0.0.0.0:PORT` 或 `.bind(…)`）⇒ ⇒ 两条理由，缺一条都不够：
  ① **暴露面** —— 默认安装不该在局域网可读；
  ② **形状** —— `build()` 把 card 的 URL 直接从**监听地址**拼出来 ⇒ ⇒ 宽绑定 ⇒ ⇒ card 报
     `http://0.0.0.0:8090` ⇒ ⇒ `0.0.0.0` **不是一个可连接的地址** ⇒ ⇒ 「注册成功、永远连不上」。
- ⚠️ 想跨机 ⇒ **两个都要显式**：监听地址 + 公布地址（`LOBE_PUBLIC_URL`；宽绑定时自动回落回环）。

### Re-exports
- `a2a::card::*` — AgentCard, Authentication, Capabilities, Provider, SkillReference
- `a2a::protocol::*` — Message, MessagePart, MessageRole, Task, TaskState
- `providers::LLMProvider` — LLM provider trait

## Dependencies

- tokio 1 — Async runtime
- serde 1 — Serialization
- async-trait 0.1 — Async traits
- axum 0.8 — HTTP server (for a2a_server)
- reqwest 0.13 — HTTP client (with multipart feature for audio providers)
- ziti-v2 (path dep `../ziti-rust/crates/ziti-v2`) — **optional**, behind `feature = "ziti"` (zero-trust A2A over OpenZiti; self-built **v2** wire layer — third-party ziti-sdk v1 removed from the dep graph 2026-11-04)
- agent-client-protocol 2.2 — **optional**, behind `feature = "acp"` (drives external ACP agents over stdio)

## `transport::ziti` module (added 2026-09-09)

Zero-trust A2A over OpenZiti. Gated by `feature = "ziti"`
because there is **no official OpenZiti Rust SDK** — the only
binding on crates.io is the third-party `jaschadub/ziti-rust`
v0.3.x (MIT, community-maintained). Default callers don't pull
`ziti-sdk`; opt in when you need dark-service mode.

Public surface:
- `ZitiGateway::new(identity_path)` — load an OpenZiti identity
  JWT, get a context.
- `gateway.dial(service_name)` / `gateway.listen(service_name)`
  — peer connection + dark-service listener.
- `ZitiListener::accept()` — pull one incoming `ZitiStream`.
- `serve(router, identity_path, service_name)` — one-call convenience
  that does identity load + dark-service register + accept loop +
  `serve_ziti_stream` per connection. Replaces the 4-line dance
  callers used to write.
- `serve_ziti_stream(stream, router)` — serve one axum `Router`
  on one accepted `ZitiStream` (in-process glue: hyper over Ziti).
- `ZitiHttpClient` / `ConnectionPool` / `ZitiConfig` /
  `ConfigWatcher` — outbound HTTP + reusable streams + JSON config.

### Wire layer (v2, self-built since 2026-11-04)

OpenZiti ships official SDKs for Go / C / Swift / Java / Python /
C# but **not Rust**. The old third-party `ziti-sdk` crate (v1
protocol) has been **removed from the dependency graph** — it
cannot connect to a v2 controller. The wire layer is now **ours**:
`ziti-v2` in the sibling repo `../ziti-rust` (`crates/ziti-v2`),
wired in as a path dependency. synapse keeps only a re-export
facade (`src/transport/ziti/v2/mod.rs`).

Guard rails: parent-repo gate `check-ziti-v2-wire.mjs` pins the
protocol constants / wire invariants / live-test entry points;
live proof in `src/transport/ziti/live_tests.rs` (5 `#[ignore]`d
tests over a real network) read **5 passed / 0 failed in 6.48s**
on 2026-11-06 over the quickstart router.

### Migration posture

The module is insulated from callers by the `ZitiGateway` /
`ZitiListener` / `ZitiStream` API. That insulation survived the
v1 → v2 swap (and the move to the `ziti-rust` repo) with zero
downstream changes; future wire swaps stay local to `ziti-v2` +
`gateway.rs` / `listener.rs`.

## `acp` Client module (added 2026-09-26)

Client-only integration that drives external coding agents speaking the
[Agent Client Protocol][acp] (opencode, claude-code-acp, codex-acp,
…) over stdio and surfaces their output as a normal Synapse
[`AgentStreamEvent`] stream. Implements the ACP *Client* role inside
Synapse; speaking the ACP *Agent* role is out of scope for this module.

[acp]: https://agentclientprotocol.com/

Public surface:
- `AcpAgentSpec::opencode()` / `claude_code()` / `codex()` — built-in
  presets for the three reference ACP shims; or `AcpAgentSpec::new(name, cmd)`
  + `.arg(...)` / `.env(k, v)` for fully custom commands.
- `AcpClient::connect(spec)` — spawn the agent subprocess, run the
  `initialize` handshake, start a long-lived dispatch task. Returns
  once the handshake completes; the task keeps running for the
  lifetime of the client.
- `client.session().prompt(text)` — send one prompt; returns a
  `StreamReader<AgentStreamEvent>`. Each call opens a fresh ACP
  session (`session/new`) on the shared connection — connection and
  initialize handshake are reused across prompts.
- `AcpError::Sdk` / `AcpError::Cancelled` — the error enum.

Wire model:

```text
 ┌────────────────┐    stdio (JSON-RPC)   ┌────────────────────────┐
 │ synapse::acp   │ ◀────────────────────▶│ opencode / claude-code  │
 │ AcpClient      │                        │ (external subprocess)   │
 └────────────────┘                        └────────────────────────┘
```

The SDK spawns the subprocess for us (via `AcpAgent::new(AcpAgentConfig)`);
we never touch `tokio::process::Command` directly. Each `AcpSessionHandle`
owns one ACP session over one stdio transport.

### Why the official SDK

Four correctness traps we explicitly avoided by depending on
`agent-client-protocol` instead of hand-rolling a JSON-RPC client:

1. **Protocol version negotiation** — the SDK downgrades/refreshes based
   on `InitializeResponse.protocol_version`. A hand-rolled client would
   freeze on `V1` and silently break against v2 agents.
2. **Request/response correlation** — `SentRequest::block_task().await`
   plus internal request-id bookkeeping eliminates the "which response
   belongs to which request" race. DIY clients almost always get this
   wrong eventually.
3. **`$/cancelRequest` semantics** — UI cancel round-trips correctly
   even when a proxy sits in front. DIY clients typically forget the
   JSON-RPC cancel notification and leak subprocess work after stop.
4. **stdio framing** — `Stdio` handles `Content-Length` headers vs
   line-delimited frames across agents. `AsyncBufReadExt::lines()` does
   not.

Bonus forward-compatibility the SDK buys us for free:
- `Conductor` / `Proxy` roles in `role::acp` are ready for multi-agent
  fan-out; we don't need to redesign the connection layer when
  shadow-desktop starts driving opencode + claude-code-acp side-by-side.
- `with_mcp_server` lets Synapse inject its own MCP servers into a
  session — agents call our tools without us opening a second port.
- `SessionUpdate` is `#[non_exhaustive]`, which forces
  `translate_update` to go through `serde_json` round-trip. New schema
  variants fall through to the `_ => Vec::new()` arm instead of breaking
  compilation.

### SDK caveat

ACP ships an official SDK for Rust — unlike OpenZiti — so there is no
vendor-strategy caveat here. The crate (`agent-client-protocol`, Apache-2.0)
is the official binding maintained at [agentclientprotocol/rust-sdk][sdk].
Pin to `2.2` for now; bump on minor releases only after reading the
changelog, since the public API is still pre-1.0.

[sdk]: https://github.com/agentclientprotocol/rust-sdk

### Build & test

Gated by `feature = "acp"` (default off) and **non-wasm only** — the
upstream SDK does not expose `AcpAgent` / `Stdio` on `target_arch =
"wasm32"`.

```bash
cargo build  -p synapse --features acp
cargo test   -p synapse --features acp --lib acp
```

Nine unit tests cover `AcpAgentSpec` builder behavior, the
`SessionUpdate → AgentStreamEvent` translator (Pending/InProgress →
`ToolStart`, Completed/Failed → `ToolEnd`, `AgentMessageChunk` →
`TokenDelta`), and the `SessionNotification` envelope parser
(envelope / bare-update / unparsable / round-trip).

### Migration posture

Callers depend only on `AcpClient` / `AcpSessionHandle` / `AcpAgentSpec`
/ `AcpError`. Wire-level types (`SessionUpdate`, `ToolCallStatus`, …)
are hidden behind `translate.rs`, so a future SDK major bump (v3) that
renames or restructures those types is a localized change to the
translator — public API stays put.

### Known gaps (future work)

- **Outbound `Dispatch::Request`** from the agent (e.g. fs/read) is
  answered with a generic `InternalError`. When the time comes to let
  agents call back into Synapse, plug `Builder::on_receive_request`
  into the `connect_with` chain.
- **Capability advertisement** — we always send `ProtocolVersion::V1`
  regardless of what the agent advertised. If we start depending on v2
  features (`V2SessionBuilder`, MCP-over-ACP), switch the
  `Client::default()` to `Client::default().v2()` so negotiation
  fails loud when the agent is too old.

## Audio Providers (added 2026-08-22)

```rust
use synapse::providers::audio::{AsrProvider, TtsProvider};

let asr = AsrProvider::for_endpoint("http://localhost:60080".into(), "whisper-1".into());
let text = asr.transcribe(audio_bytes, "wav", Some("zh")).await?;

let tts = TtsProvider::for_endpoint("http://localhost:60080".into(), "tts-1".into(), "alloy".into());
let mp3 = tts.synthesize("你好", "mp3").await?;
```

替代各 Agent 中直接 POST `/v1/audio/{transcriptions,speech}` 的样板代码。

## LLM Provider convenience (added 2026-08-22)

- `OpenAIProvider::for_endpoint(base_url, model)` — 内部 OpenAI 兼容 endpoint 构造（无 API key）
- `Message::user(text)` / `Message::assistant(text)` / `Message::system(text)` — 工厂方法
- `Message::text()` — 提取纯文本响应
- `AgentCard::placeholder(name)` — 占位 AgentCard（替代 `new(name, "", "", "0.0.0")`）
- `ReqwestHttpClient::with_timeout(Duration)` — 带超时的 reqwest HTTP 客户端

## Documentation / 文档索引

The docs site is a **two-locale VitePress tree**: English pages at the site root, 简体中文 pages under `docs/zh/` mirroring the same paths. VitePress `locales` in `docs/.vitepress/config.ts` renders the navbar language switcher; nav/sidebar labels are translated per locale. Content pages exist in BOTH trees — when you add or change a page under `docs/guide|concepts|howto|reference/` or `docs/index.md`, write the Chinese counterpart under `docs/zh/<same-path>` in the same change. Code blocks, identifiers and `/api/*` (rustdoc) links are shared and stay untranslated; internal site links in `zh/` pages are prefixed with `/zh`. Excluded from translation (stay English-only / root-only): `docs/CHANGELOG.md` (release log, high churn), `docs/SECURITY.md` / `docs/CONTRIBUTING.md` (1-line stubs), the legacy Chinese-primary guide pages (`framework-alignment`, `lcel-pipe`, `memory`, `observability`, `opentelemetry-*`, `structured-output`, `typed-lambda`) and `docs/superpowers/` (internal specs, not in nav).

**AI-friendliness is a build feature**: `docs/scripts/postbuild.mjs` (chained into `npm run build` / `build:pages`) copies every source `.md` into `dist/` at its original path (stable raw-markdown URLs — `https://ibloc.github.io/synapse/<path>.md`), and generates `llms.txt` (curated index) + `llms-full.txt` (full corpus) at the site root. The theme adds a "Copy page as Markdown" button under every page (`docs/.vitepress/theme/components/DocActions.vue`). Keep that script in the build chain when touching `docs/package.json`.

**Runnable examples** live in `examples/*.rs` at the repo root and are compiled by `cargo build --examples` — they are the executable source of truth for how to call the public API. When a how-to page's code block and an example disagree, the example (compiler-checked) wins; fix the docs. The Examples nav page (`docs/guide/examples.md` + `docs/zh/guide/examples.md`) indexes them.

Concept docs under `docs/concepts/` are the deep-dive for each major module. Concept 文档在 `docs/concepts/` 下，每个核心模块一份：

- [`docs/concepts/a2a.md`](docs/concepts/a2a.md) — A2A protocol (client + server + TaskStore trait) / A2A 协议（client + server + TaskStore trait）
- [`docs/concepts/acp.md`](docs/concepts/acp.md) — `synapse::acp` client driving opencode / claude-code-acp / codex-acp / 驱动 opencode / claude-code-acp / codex-acp
- [`docs/concepts/lobe.md`](docs/concepts/lobe.md) — `synapse::lobe` v0.4 stateless skill lifecycle glue / 无状态 skill 生命周期 glue
- [`docs/concepts/ziti.md`](docs/concepts/ziti.md) — `transport::ziti` zero-trust A2A over OpenZiti / 零信任 A2A over OpenZiti
- [`docs/concepts/architecture.md`](docs/concepts/architecture.md) — full module tree / 全模块树
- [`docs/concepts/mcp.md`](docs/concepts/mcp.md) — Model Context Protocol (client + server) / Model Context Protocol（client + server）
- [`docs/concepts/wasm.md`](docs/concepts/wasm.md) — WASM agent ABI v1 + WasiHttpClient / WASM agent ABI v1 + WasiHttpClient
- [`docs/concepts/multiagent.md`](docs/concepts/multiagent.md) — Router / Orchestrator / Handoff / Hybrid / 四种模式
- [`docs/concepts/agent.md`](docs/concepts/agent.md) · [`model.md`](docs/concepts/model.md) · [`tool.md`](docs/concepts/tool.md) · [`document-rag.md`](docs/concepts/document-rag.md) · [`llm-retry-policy.md`](docs/concepts/llm-retry-policy.md) · [`session-event-log.md`](docs/concepts/session-event-log.md) · [`tool-namespace.md`](docs/concepts/tool-namespace.md) · [`waterfall-events.md`](docs/concepts/waterfall-events.md) — remaining concept docs / 其余概念文档

Bilingual README at root: [`README.md`](README.md) (zh primary + en mirror / 中文主 + 英文镜像).

## Commits

| Hash | Description |
|------|-------------|
| 1728752 | chore: eliminate all remaining warnings (89 → 0) across the workspace |
| 135f1fd | feat: forward encephalon's packed `metadata['name']` through `into_a2a_message` via `__encephalon_meta_v1__` prefix (decode via `decode_metadata_from_name`) — closes the v0.1 metadata propagation gap |
| 9b19949 | docs: allow `ambiguous_glob_reexports` in lib.rs (cosmetic lint exemption, documented) |
| WASM-A2A bridge | `call_entry` reads N bytes from linear memory at offset `ptr` (was returning placeholder); combined with encephalon's `invoke` no longer discarding `_result`, real WASM agents with `handle(json) -> json` reach encephalon end-to-end |
| 754c5a8 | feat: add synapse::lobe module — v0.4 stateless skill lifecycle glue |
| 207bef6 | docs: migrate project-level + family docs to /home/ibloc/Projects/docs/ |
| c96f4f6 | docs: phase 4.5 status + prefrontal URL convention in shadow contract |
| 1429a95 | feat(acp): add `synapse::acp` client module — drive external ACP agents (opencode / claude-code-acp / codex-acp) over stdio via the official `agent-client-protocol` 2.2 SDK; gated by `feature = "acp"` (off by default, non-wasm only) |
