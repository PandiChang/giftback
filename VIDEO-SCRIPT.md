# GiftBack — 90-second demo video script / 90 秒演示视频脚本

Optional field (`mandatoryVideoLink=false`); record only after the exact
narration is approved. Screen-record the testnet explorer pages and a
terminal; no face, no mainnet keys. English narration with Chinese
对照 for approval (中文只供核对，不进成片字幕时可删).

可选字段；确切旁白批准后再录。录 testnet 浏览器页面+终端，不出镜、
不用主网钥匙。

Contract / 合约: `CDLFMULX3GU7COJKSAFG5FRR3WMEO3YH3G54LTAVTDD4ZSCCZPZL4LBW`
Explorer: https://stellar.expert/explorer/testnet/contract/CDLFMULX3GU7COJKSAFG5FRR3WMEO3YH3G54LTAVTDD4ZSCCZPZL4LBW

| Time | On screen / 画面 | Narration (EN) | 中文对照 |
|---|---|---|---|
| 0–12s | Title card: "GiftBack — gift cards that give back what's left"; a card balance draining to a stranded remainder / 标题卡，卡余额剩一截花不掉 | "Gift cards quietly keep the money nobody spends. Expired and stranded balances become issuer profit — paid for by the person who bought the gift." | 礼品卡会悄悄吞掉没人花完的钱。过期和花不掉的余额变成发行方利润，由买礼物的人买单。 |
| 12–25s | README status box; contract page on testnet explorer / README 状态框 + testnet 合约页 | "GiftBack is one Soroban contract, live on Stellar testnet. A sender locks XLM or a stablecoin into a card for one recipient, at one merchant, with an expiry." | GiftBack 是一个 Soroban 合约，已部署在 Stellar testnet。送礼人把 XLM 或稳定币锁进一张卡，指定收礼人、商家和到期时间。 |
| 25–45s | Demo card 1 txs in order: create 10 XLM → merchant adds 1 XLM bonus → partial redeem; highlight merchant receiving principal + proportional bonus / 依次点开建卡、加赠、消费三笔交易，高亮商家到账含比例加赠 | "The merchant adds a bonus match that is released only in proportion to principal redeemed — the promotion is paid for only as real sales happen. Here: a 10 XLM card, a 1 XLM bonus, and a partial redemption paying the merchant principal plus the bonus share it earned." | 商家加赠只按本金消费比例释放——促销只为真实发生的销售付费。这里是 10 XLM 的卡、1 XLM 加赠，一次分次消费，商家收到本金加这笔消费挣得的加赠份额。 |
| 45–60s | Regift tx, then redeem by the new recipient / 转赠交易，新收礼人再消费 | "The recipient can regift the card, and the new holder keeps spending. Balances and merchant stay exactly the same." | 收礼人可以转赠，新持有人继续消费，余额和商家分毫不变。 |
| 60–78s | Demo card 2 expiry give-back tx `112b3a87…ae26`; highlight 2 XLM back to sender, 0.2 XLM bonus back to merchant / 第二张卡过期退款交易，高亮 2 XLM 回送礼人、0.2 XLM 加赠回商家 | "And the give-back: at expiry, anyone can trigger the refund. Unspent principal returns to the sender, unreleased bonus returns to the merchant. No breakage — this transaction returns 2 XLM and 0.2 XLM, on-chain." | 然后是退款：到期后任何人可触发。没花完的本金退回送礼人，没释放的加赠退回商家。没有沉淀利润——这笔交易在链上退回 2 XLM 和 0.2 XLM。 |
| 78–90s | Terminal: `cargo test` 10/10, `node --test` 12/12; repo URL end card / 终端跑两套测试，仓库链接收尾 | "No admin, no pause switch, no protocol fee. Exact accounting, ten contract tests, twelve model and demo tests. GiftBack — gift cards that give back what's left." | 没有管理员、没有暂停开关、没有协议费。记账精确，10 个合约测试、12 个模型与演示测试。GiftBack——会退回剩余金额的礼品卡。 |

## Production status & landing plan / 落地状态

- Timed captions: [`VIDEO-CAPTIONS.srt`](VIDEO-CAPTIONS.srt) (13 cues,
  0.5–89.5s, text verbatim from the EN column above) — burn in or upload
  as a caption track; do not retype.
- A 90.0s timing draft (slides + synthetic narration, clearly labelled
  on-screen as not explorer screenshots) has been assembled locally to
  prove the script fits 90 seconds; it is a rehearsal cut, **not**
  published, and its test-count line predates the 12/12 count above, so
  it must be re-rendered or replaced before any upload.
- Plan A (preferred): screen-record the six testnet explorer transactions
  in order, then the terminal test run. Plan B (fallback): screen-record
  `demo.html` scenarios A→B (rounding, then give-back) plus the README
  status box — same narration, no wallet, no signing.
- Narration route still to confirm before recording: approved synthetic
  voice vs human voice vs captions-only. The exact EN text above is the
  approval unit; any wording change re-times the SRT.
- Publish only to an unlisted/public link that opens without login;
  paste into the DoraHacks video field and read it back. No link, no
  claim — the field is optional and stays empty until a real upload exists.

落地状态：字幕文件已随仓（13 条，0.5–89.5 秒，与英文旁白逐字一致）；
90 秒计时草稿已本地合成验证时长（幻灯+合成旁白，画面明标非链上截图），
未发布且测试计数已过期，上传前须重渲或换真录屏。旁白方式与确切文本
批准前不录不传；视频字段可选，无真链接不填。

## Recording checklist / 录制清单
- [ ] Narration approved verbatim before recording / 旁白确切文本先批准
- [ ] Explorer pages pre-opened in tx order, testnet clearly visible /
      交易页按序预开，testnet 标识可见
- [ ] No wallet popups, no seed phrases, no personal info on screen /
      画面无钱包弹窗、无助记词、无个人信息
- [ ] 1080p, captions from the EN column, ≤ 90s / 1080p，英文字幕，≤90 秒
- [ ] Upload unlisted/public, paste link into DoraHacks video field,
      read back / 上传后链接填入投稿视频字段并回读
