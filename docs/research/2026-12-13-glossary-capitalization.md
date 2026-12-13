# ドメイン用語の文中での大文字化

調査日: 2026-12-13。

## 要約

英語 OSS 文書では、用語集や見出しに載る語でも、通常の本文で普通名詞として使うなら小文字が妥当な既定値である。
類似リンター 4 件と周辺の仕様・用語集で小文字の用例を確認した。API の正式な種類名などは別扱いとなることがある。

Matt Pocock の `domain-modeling` は、用語集の定義で別の登録語を参照するときに太字を使うよう明示している。テンプレートは
`an **Order**` のように大文字でも示すが、通常の文書全体に大文字化を求める規定は確認できなかった。上流自身も、用語集では
`**Decision ticket**`、利用者向けの通常の本文では `decision ticket` と書き分けている。

採用または由来を明示した下流では、通常の文中で大文字にする例と小文字にする例の両方が見つかった。確認した 7
リポジトリの抜粋では、大文字の実例が 1 件、小文字の実例が 6
件だった。これは用例の存在を示すために選んだ標本であり、採用者全体の割合ではない。

## 英語 OSS 文書の実例

文頭、見出し、参照されるページ名、コード識別子を除き、各資料が説明対象の概念を普通名詞として文中でどう書くかを比較した。
類似リンターの公式文書を 1 ページずつ選んだところ、4 件すべてで `rule` または `rules` の小文字の用例を確認した。
対象ページ内の全出現の集計でも、OSS 全体からの無作為抽出でもない。

| 公式文書 | 本文の用例 |
| --- | --- |
| [commitlint: Rules configuration](https://commitlint.js.org/reference/rules-configuration.html) | “disables the rule” |
| [Gitlint: Built-in Rules](https://jorisroovers.github.io/gitlint/0.19.x/rules/builtin_rules/) | “built-in rules and their options” |
| [ESLint: Core Concepts](https://eslint.org/docs/latest/use/core-concepts/#rules) | “specific to that rule” |
| [Ruff: The Ruff Linter](https://docs.astral.sh/ruff/linter/#rule-selection) | “The set of enabled rules” |

この傾向はリンターの `rule` に限らない。
[Git のマニュアル](https://git-scm.com/docs/git-interpret-trailers#_description) は明示的に定義する概念でも
`the trailer block`、[Conventional Commits 1.0.0 の仕様](https://www.conventionalcommits.org/en/v1.0.0/#specification)
は `after the body` や `in the footer` と書く。
[Ansible の用語集](https://docs.ansible.com/projects/ansible/latest/reference_appendices/glossary.html#term-Plays) では
`a list of plays`、`the tasks` と書き、[GitLab の推奨語リスト][gitlab-word-list] は `merge request` を小文字と明記する。
[GitLab の公開文書](https://docs.gitlab.com/user/project/merge_requests/) にも `link a merge request to an issue`
とある。

[Google の技術文書スタイルガイド][google-style] は、固有名詞などの理由がない限り、用語集の見出し語にも小文字を使うよう
求め、大文字と小文字の差だけで意味を伝えないよう勧める。[Microsoft の文書スタイルガイド][microsoft-style] も、文頭や
固有名詞などを除いて小文字を既定とする。これらは編集方針の根拠であり、OSS での頻度を測ったデータではない。

一方、[Kubernetes のスタイルガイド][kubernetes-style] は、一般的な説明と API オブジェクトの種類名を区別し、後者は
UpperCamelCase で書くよう定める。[Pods の説明](https://kubernetes.io/docs/concepts/workloads/pods/) には `a Pod` と
`a container` の両方がある。この種の大文字表記は実在するが、用語集に登録した普通名詞を一律に大文字にする方針とは異なる。

[gitlab-word-list]: https://docs.gitlab.com/development/documentation/styleguide/word_list/#merge-request
[google-style]: https://developers.google.com/style/capitalization
[microsoft-style]: https://learn.microsoft.com/en-us/style-guide/capitalization
[kubernetes-style]: https://kubernetes.io/docs/contribute/style/style-guide/#use-upper-camel-case-for-api-objects

## 上流の規定と用例

- **旧 `CONTEXT.md` の形式:** 2026-05-19 の変更直前の
  [テンプレート](https://github.com/mattpocock/skills/blob/bc32841b2e9782956c71430d0dfa8162d41c3e9e/skills/engineering/grill-with-docs/CONTEXT-FORMAT.md#L12-L47)
  では、定義内は `a customer` や `orders`、別枠の Relationships と対話例では `a **Customer**`、`an **Order**`
  と書いている。Relationships
  の規定には太字が明記されていた。[2026-05-19 の変更](https://github.com/mattpocock/skills/commit/e7df78bb81da39c537be810e622d2b90bbdc7dc5)
  で Relationships、対話例、Flagged ambiguities
  をテンプレートから除いた。[v1.3.0 の変更履歴](https://github.com/mattpocock/skills/blob/984a2c023c9fb42bb6ea40c70a652284a109dc05/CHANGELOG.md#L25)
  によると、`CONTEXT.md` と `CONTEXT-MAP.md` は `GLOSSARY.md` と `GLOSSARY-MAP.md` に改名された。
- **現行の形式:** [2026-11-25 の変更](https://github.com/mattpocock/skills/pull/1485/files)
  は、関係を定義文の中で表現するため、定義中の `a customer` や `orders` を `its **Customer**`、`an **Order**`
  などに置き換えた。[現行テンプレートの規則](https://github.com/mattpocock/skills/blob/8497ce434abe59d36dc159ef47d46b4f84912c4f/skills/engineering/domain-modeling/GLOSSARY-FORMAT.md#L12-L31)
  は “Bold other glossary terms inside a definition”
  であり、大文字はその書式例から読み取れる。強調の範囲は定義内であり、用語集の外に適用する規定や、大文字化そのものを独立に求める規定ではない。
- **上流自身の使い分け:**
  [ルート用語集](https://github.com/mattpocock/skills/blob/8497ce434abe59d36dc159ef47d46b4f84912c4f/GLOSSARY.md#L7-L19)
  の定義文は `inside an **Issue tracker**` や `a child **Issue**`
  とする。一方、[同じコミットの Wayfinder の利用者向け説明](https://github.com/mattpocock/skills/blob/8497ce434abe59d36dc159ef47d46b4f84912c4f/docs/engineering/wayfinder.md#L1-L8)
  は `of **decision tickets** on your issue tracker` とする。`decision tickets`
  は太字でも小文字であり、強調と大文字化は別である。[Triage の説明](https://github.com/mattpocock/skills/blob/8497ce434abe59d36dc159ef47d46b4f84912c4f/docs/engineering/triage.md#L1-L8)
  も `of **triage roles**` と書く。
- **大文字の説明例もある:**
  [スキル本体](https://github.com/mattpocock/skills/blob/8497ce434abe59d36dc159ef47d46b4f84912c4f/skills/engineering/domain-modeling/SKILL.md#L44-L62)
  と
  [公式解説](https://www.aihero.dev/skills-domain-modeling)（[固定版の対比例](https://github.com/mattpocock/skills/blob/8497ce434abe59d36dc159ef47d46b4f84912c4f/docs/engineering/domain-modeling.md#L11-L20)、[会話例](https://github.com/mattpocock/skills/blob/8497ce434abe59d36dc159ef47d46b4f84912c4f/docs/engineering/domain-modeling.md#L46-L50)）には
  `the Customer or the User` や `cancels entire Orders`
  がある。ただし、いずれも概念の区別や矛盾を指摘する例である。[同じ解説の FAQ](https://github.com/mattpocock/skills/blob/8497ce434abe59d36dc159ef47d46b4f84912c4f/docs/engineering/domain-modeling.md#L69-L76)
  は、同義語の統制はモジュール名などの命名箇所で効き、通常の散文でははるかに重要度が低いと説明する。これは語の選び方の説明であって、小文字化の規則ではない。

## 下流の実例

GitHub の認証付きコード検索で `"mattpocock/skills" filename:GLOSSARY.md` と `"mattpocock/skills" filename:CONTEXT.md`
を検索した（`gh api -X GET search/code -f q='…'`）。検索時の `total_count` はそれぞれ 106 件と 171
件で、ファイルの候補数であり、利用者数ではない。Issue・PR 検索（`gh search issues '…' --include-prs`）でも
`"mattpocock/skills" "glossary"`、`"mattpocock/skills" "context.md"`、`"grill-with-docs" "context.md"`
を試した。スキル集のコピー・翻訳・配布や、ファイル名が一致するだけのリポジトリは、採用事例として数えていない。

以下では、プロジェクト自身の用語について、用語集に加えて由来を明記した記録があり、同じ固定コミットの通常の文書で同じ意味を持つ語が見つかった抜粋を示す。見出し、用語集の見出し語自体、識別子、固有名詞、文頭による大文字化は判定に含めない。太字の有無と大文字・小文字は別々に見る。

| リポジトリ | 採用・参照の根拠と用語集 | 用語集の外での文中表記 |
| --- | --- | --- |
| `rtonneau/rsoda` | [用語集](https://github.com/rtonneau/rsoda/blob/215d997da3aea766a9a3c0d797e922b7c78eb1f2/.work/GLOSSARY.md#L3-L17) のコメントが `domain-modeling` の形式を流用したと明記。[用語集の定義](https://github.com/rtonneau/rsoda/blob/215d997da3aea766a9a3c0d797e922b7c78eb1f2/.work/GLOSSARY.md#L26-L44) でも `a Reference implementation run` と書く。 | [README](https://github.com/rtonneau/rsoda/blob/215d997da3aea766a9a3c0d797e922b7c78eb1f2/README.md#L96-L103): `with the Reference implementation`、`It reads Golden files`。大文字・太字なし。 |
| `Sekers/dev-home-toolkit` | [ADR 0075](https://github.com/Sekers/dev-home-toolkit/blob/551e3d9d8d0f086c68d0762c00ddc0eacef61cd0/docs/development/decisions/0075-glossary.md#L3-L25) が `domain-modeling` の形式と、11 月 26 日に確認した定義内の太字規定を採用したと明記。[用語集](https://github.com/Sekers/dev-home-toolkit/blob/551e3d9d8d0f086c68d0762c00ddc0eacef61cd0/docs/development/glossary.md#L79-L85) に `Single-PC mode`。 | [README](https://github.com/Sekers/dev-home-toolkit/blob/551e3d9d8d0f086c68d0762c00ddc0eacef61cd0/README.md#L174-L181): `and, in single-PC mode`。語頭は小文字。用語集でも [別項目の定義](https://github.com/Sekers/dev-home-toolkit/blob/551e3d9d8d0f086c68d0762c00ddc0eacef61cd0/docs/development/glossary.md#L32-L42) に `an **agent product**` と、太字で小文字を使う。 |
| `catesworks/log-cli` | [採用 PR](https://github.com/catesworks/log-cli/pull/4) が Pocock の用語集形式を明記。[用語集の定義](https://github.com/catesworks/log-cli/blob/9641350c460d022e117b7fa24021e35461f9efcf/GLOSSARY.md#L112-L129) では `in the **Detail pane**`。 | [ADR](https://github.com/catesworks/log-cli/blob/9641350c460d022e117b7fa24021e35461f9efcf/docs/adr/0002-mixed-log-entry-model.md#L9-L16): `and one detail pane can render all input kinds`。小文字。 |
| `catesworks/bambu-cli-mcp` | [採用 PR](https://github.com/catesworks/bambu-cli-mcp/pull/3) が同形式を明記。[用語集の定義](https://github.com/catesworks/bambu-cli-mcp/blob/04d740a70630e5c683e2f001088bd4e66835846c/GLOSSARY.md#L63-L70) では `fits the **Build volume**`。 | [README](https://github.com/catesworks/bambu-cli-mcp/blob/04d740a70630e5c683e2f001088bd4e66835846c/README.md#L209-L215): `until all fit build volume`。小文字。 |
| `lucastkacz/ficha` | [採用 PR](https://github.com/lucastkacz/ficha/pull/22) が Pocock のセットアップと `/grill-with-docs` の実行を明記。[用語集](https://github.com/lucastkacz/ficha/blob/64e8f81ec26e7781989ab16ce13d991b16e2d681/CONTEXT.md#L117-L136) に `Appearance` と `Suppression`。 | [ADR](https://github.com/lucastkacz/ficha/blob/64e8f81ec26e7781989ab16ce13d991b16e2d681/docs/adr/0003-cards-appear-when-due.md#L1-L9): `during a suppression`、`an appearance holds only a few cards`。小文字。 |
| `PositiveControl/rails-rocket-sheep` | [採用 PR](https://github.com/PositiveControl/rails-rocket-sheep/pull/22) が `mattpocock/skills` の `CONTEXT.md` からの移植を明記。配布文書に実際に用いる [用語集](https://github.com/PositiveControl/rails-rocket-sheep/blob/c081dfc79cfe8a01efcbb221b43ea3cd37d8da34/templates/docs/system/vocabulary.md#L19-L38) に `Tracker tier` と `Gate`。 | [ワークフロー説明](https://github.com/PositiveControl/rails-rocket-sheep/blob/c081dfc79cfe8a01efcbb221b43ea3cd37d8da34/templates/WORKFLOW.md#L119-L125): `Everything crossing into the human lane is a gate.` 小文字。 |
| `ojfbot/core` | [採用 PR](https://github.com/ojfbot/core/pull/81) が Pocock のスキルを採用する計画とその実施を明記。[用語集](https://github.com/ojfbot/core/blob/3dd9970be1d1e41ef1d11ba510134521fb031140/domain-knowledge/GLOSSARY.md#L159-L175) に `Sibling repo`。 | [ADR](https://github.com/ojfbot/core/blob/3dd9970be1d1e41ef1d11ba510134521fb031140/decisions/adr/0044-ubiquitous-language-layer.md#L22-L31): `symlinked into every sibling repo`。小文字。 |

7 リポジトリは 6 オーナーに属する。`catesworks` の 2 件は、ほぼ同じ説明文で追加されたため、独立した 2
チームの判断とはみなせない。上表の分母は全検索結果ではなく、採用が確認でき、比較できる箇所まで読んだ便宜標本である。公開の採用記録が検索に載るプロジェクトに偏り、スキルの版、導入時期、用語集の外の文書の種類もそろえていない。特に、規則追加前の用例から追加後の採用状況は推定できない。また、抜粋の大小文字は確認できても、プロジェクト全体での一貫性、表記を選んだ理由、スキルを導入したことによる変化までは確認できない。

## commit-msg-lint への含意

調査時点の [用語集][old-glossary] には `a Lint Rule`、[仕様書][old-format] には `Each width Rule` や
`in Display Columns` とあった。用語を統一することと、見出し語の大文字を文中でも維持することは別である。

### 表記が定着した経緯

- [最初の用語集と要件書 (`20c3218`)][initial-docs] は日本語で書かれており、その時点ですでに文中で
  `Header`、`Lint Rule`、`Display Column` などを使っていた。
- [用語集の英訳 (`aeacb39`)][glossary-translation] は、英語の文中にも `the Header` や `the Type` を残した。同じ日の
  [英語リファレンス (`aca06dc`)][initial-reference] も `a Header` や `Rule defaults` と書いた。
- [後続の trailer 対応 (`de7e90b`)][trailer-change] では、新規用語 `Trailer block`
  にも同じ表記が使われた。この流れは前例踏襲と整合するが、個々の執筆者やエージェントが何を根拠に表記を選んだかはコミットから確定できない。[初期のエージェント向け文書][initial-agent-doc]
  は用語の統一を求めたが、大文字小文字は指定していなかった。

[old-glossary]: https://github.com/sgryjp/commit-msg-lint/blob/ebdddacef45d068689b94a25ea2724a25592c09a/GLOSSARY.md#language
[old-format]: https://github.com/sgryjp/commit-msg-lint/blob/ebdddacef45d068689b94a25ea2724a25592c09a/docs/references/message-format.md#L203-L216
[initial-docs]: https://github.com/sgryjp/commit-msg-lint/commit/20c3218f465faa87dd17ef44dd04f84bf6373741
[glossary-translation]: https://github.com/sgryjp/commit-msg-lint/commit/aeacb39a588f22ffd5bd90ce279b43e8282fe996
[initial-reference]: https://github.com/sgryjp/commit-msg-lint/blob/aca06dcb6815eab166bfa41d838b6352904daf62/docs/message-format.md#L1-L7
[trailer-change]: https://github.com/sgryjp/commit-msg-lint/commit/de7e90b6c3f00bcc4bca1b01440bb211a268e304
[initial-agent-doc]: https://github.com/sgryjp/commit-msg-lint/blob/40e2d2f70d196436c0773031f133ce0549c4da34/docs/agents/domain.md#L41-L45

### 変更後の方針

本文では同じ概念を `lint rule`、`width rule`、`display column`、`trailer block` と書いても、定義や語の選択は変わらない。
用語集と対応する概念を目立たせる効果は大文字化にもあるが、その区別が必要な箇所では初出の説明や用語集へのリンクのほうが
明示的である。正式名称の `Conventional Commits` や、大文字小文字が機能上の意味を持つ `BREAKING CHANGE` は維持する。
この表記の選択は、[設計原則](../design-principles.md) で定めた表示幅の測定や警告とエラーの区別を変更しない。
