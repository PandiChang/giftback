# GiftBack — 90-second demo video script / 90 秒演示视频脚本

Optional field (`mandatoryVideoLink=false`). Status as of 2026-12-24:
a final local cut exists — 90.0s, 1920×1080, nine locally generated
slides with synthetic (text-to-speech) English narration, burned-in
captions plus an embedded English caption track. It is **not** an
explorer screen recording, not a human voice, and no real merchant is
shown; every slide footer says so (`Local synthesis + synthetic
narration - not explorer screenshots`). The cut is **not published
yet and has no link**: the exact narration text, title/description
and upload platform/visibility are still pending approval, so the
DoraHacks video field stays empty until a real upload exists and is
read back. English narration below with Chinese 对照 for approval
(中文只供核对，不进成片字幕).

可选字段。截至 2026-12-24：90.0 秒本地终检成片已备（1920×1080、
9 张本地生成幻灯 + 合成英文旁白 + 烧录字幕 + 内嵌英文字幕轨），
**不是** explorer 录屏、不是真人旁白、无真实商家，画面页脚已明标；
**未发布、无链接**，旁白确切文本/标题描述/平台可见性待批准，
批准并上传回读前视频字段保持空、不填假链接。

Contract / 合约: `CDLFMULX3GU7COJKSAFG5FRR3WMEO3YH3G54LTAVTDD4ZSCCZPZL4LBW`
Explorer: https://stellar.expert/explorer/testnet/contract/CDLFMULX3GU7COJKSAFG5FRR3WMEO3YH3G54LTAVTDD4ZSCCZPZL4LBW

| Time | On screen / 画面 | Narration (EN) | 中文对照 |
|---|---|---|---|
| 0–12s | Slide 1/9 title card: "GiftBack - gift cards that give back what's left"; spent / stranded-remainder balance bar / 幻灯1标题卡，余额条标 spent 与 stranded remainder | "Gift cards quietly keep the money nobody spends. Expired and stranded balances become issuer profit — paid for by the person who bought the gift." | 礼品卡会悄悄吞掉没人花完的钱。过期和花不掉的余额变成发行方利润，由买礼物的人买单。 |
| 12–25s | Slide 2/9 "One Soroban contract" with the full testnet contract ID and explorer path printed as text (not a screenshot) / 幻灯2单合约，合约 ID 全长与 explorer 路径以文字印出（非截图） | "GiftBack is one Soroban contract, live on Stellar testnet. A sender locks XLM or a stablecoin into a card for one recipient, at one merchant, with an expiry." | GiftBack 是一个 Soroban 合约，已部署在 Stellar testnet。送礼人把 XLM 或稳定币锁进一张卡，指定收礼人、商家和到期时间。 |
| 25–45s | Slides 3–5/9 demo card 1 in order: create 10 XLM → merchant adds 1 XLM bonus → partial redeem, merchant receives 3.63 XLM (3.3 principal + 0.33 earned bonus); each slide prints its full testnet tx hash / 幻灯3–5依次建卡、加赠、消费，商家到账 3.63 XLM，每张印全长交易哈希 | "The merchant adds a bonus match that is released only in proportion to principal redeemed — the promotion is paid for only as real sales happen. Here: a 10 XLM card, a 1 XLM bonus, and a partial redemption paying the merchant principal plus the bonus share it earned." | 商家加赠只按本金消费比例释放——促销只为真实发生的销售付费。这里是 10 XLM 的卡、1 XLM 加赠，一次分次消费，商家收到本金加这笔消费挣得的加赠份额。 |
| 45–60s | Slide 6/9 regift, then redeem by the new recipient (1 XLM + 0.10 XLM bonus = 1.10 XLM to merchant; abbreviated tx hashes printed) / 幻灯6转赠后新收礼人再消费（商家到账 1.10 XLM，哈希缩写印出） | "The recipient can regift the card, and the new holder keeps spending. Balances and merchant stay exactly the same." | 收礼人可以转赠，新持有人继续消费，余额和商家分毫不变。 |
| 60–78s | Slide 7/9 demo card 2 expiry give-back, full tx hash printed (`112b3a87…ae26`): 2 XLM back to sender, 0.2 XLM bonus back to merchant / 幻灯7第二张卡过期退款，全长哈希印出，2 XLM 回送礼人、0.2 XLM 加赠回商家 | "And the give-back: at expiry, anyone can trigger the refund. Unspent principal returns to the sender, unreleased bonus returns to the merchant. No breakage — this transaction returns 2 XLM and 0.2 XLM, on-chain." | 然后是退款：到期后任何人可触发。没花完的本金退回送礼人，没释放的加赠退回商家。没有沉淀利润——这笔交易在链上退回 2 XLM 和 0.2 XLM。 |
| 78–90s | Slide 8/9 printed test results (`cargo test` 10 passed, `node --test` 12 pass / 0 fail, re-verified 2026-12-24; not a live terminal recording), then slide 9/9 end card with repo URL and abbreviated contract ID / 幻灯8印测试结果（非终端录屏），幻灯9仓库链接与合约缩写收尾 | "No admin, no pause switch, no protocol fee. Exact accounting, ten contract tests, twelve model and demo tests. GiftBack — gift cards that give back what's left." | 没有管理员、没有暂停开关、没有协议费。记账精确，10 个合约测试、12 个模型与演示测试。GiftBack——会退回剩余金额的礼品卡。 |

## Production status & landing plan / 落地状态

- Timed captions: [`VIDEO-CAPTIONS.srt`](VIDEO-CAPTIONS.srt) (13 cues,
  0.5–89.5s, text verbatim from the EN column above, including
  "ten contract tests, twelve model and demo tests"). The local cut
  carries them burned in and as an embedded English caption track;
  on upload, also attach this SRT as the English caption track and do
  not let platform auto-captions become the default. Cue timing is
  segment-aligned; a few intra-segment cues lag the synthetic voice
  by ~2s — if the narration is re-rendered after approval, re-time
  every cue to the voice windows in the same pass.
- Local final cut (QC'd 2026-12-24, not published): 90.000s,
  1920×1080, 30fps, H.264 + AAC mono 48kHz + embedded English
  captions; nine slides, synthetic narration, footer disclosure on
  every slide, file metadata title/description carrying the same
  disclosure. Amounts shown are Stellar testnet amounts (10 / 1 /
  3.63 / 1.10 / 2 / 0.2 XLM) with no USD value and no real merchant.
  The earlier timing draft with the stale "eleven" test count is
  superseded and must never be uploaded.
- Intended upload title (pending approval, paste verbatim; the file
  metadata title uses a hyphen where this uses an em dash — do not
  accept platform autofill): `GiftBack — Stellar gift cards that
  give back what's left (90s testnet demo)`. Intended description
  opens with this disclosure (pending approval): "Disclosure: this
  90-second demo uses locally generated slides and a synthetic
  (text-to-speech) narration. It is not a screen recording of the
  block explorer and the voice is not a human recording. Every
  transaction amount shown is from the Stellar testnet deployment
  linked below; testnet amounts have no USD value and no real
  merchant is shown." Chapters match the table above:
  0:00 problem / 0:12 one Soroban contract / 0:25 bonus match /
  0:45 regift / 1:00 expiry give-back / 1:18 exact accounting.
- Optional replacement (not done): screen-record the six testnet
  explorer transactions and a terminal test run with the same
  narration. If that replaces the slide cut, the disclosure above
  must be rewritten to match before upload — never publish either
  cut under the other cut's disclosure.
- Approval gate: exact narration text + synthetic-voice route,
  title/description/thumbnail, and platform/account/visibility are
  pending approval. Any narration wording change re-times the SRT
  and re-renders the cut. Publish only to an unlisted/public link
  that opens without login, declare synthetic content where the
  platform asks, paste the link into the DoraHacks video field and
  read it back. No link, no claim.

落地状态：字幕随仓（13 条，0.5–89.5 秒，与英文旁白逐字一致，
含 ten/twelve 计数句），成片烧录+内嵌双轨，上传时另挂 SRT 英文轨、
不用平台自动字幕当默认；段内个别 cue 滞后合成音约 2 秒，批准后
若重渲须逐 cue 重排。本地终检成片 90.000 秒/1920×1080/9 幻灯+
合成旁白、页脚与元数据均带诚实标注，金额为 testnet XLM 无 USD
价值、无真实商家；旧 eleven 草稿已作废禁传。拟用标题/描述首段
披露/章节如上（待批准，标题破折号版逐字粘贴、不用元数据自动填充）。
可选真录屏替换未做，若替换须先改披露再传。旁白确切文本+方式、
标题描述缩略图、平台可见性待批准；批准上传回读前视频字段保持空。

## Publish checklist / 发布清单
- [x] Local cut QC'd: 90.000s, 1080p, captions verbatim (ten/twelve),
      footer + metadata disclosure, no wallet/seed/personal info /
      本地成片终检：90 秒、1080p、字幕逐字、页脚与元数据披露、
      无钱包/助记词/个人信息
- [ ] Narration exact text + synthetic-voice route approved /
      旁白确切文本与合成音方式批准
- [ ] Title / description / thumbnail exact text approved /
      标题/描述/缩略图确切文本批准
- [ ] Platform + account + visibility (unlisted/public) approved;
      synthetic-content declaration answered honestly on upload /
      平台+账号+可见性批准，上传时如实申报合成内容
- [ ] Upload the QC'd cut (never the stale "eleven" draft), attach
      SRT as English track, read back logged-out, paste link into
      DoraHacks video field and read back / 上传终检成片（禁旧草稿）、
      挂 SRT 英文轨、无登录回读、链接填字段并回读
