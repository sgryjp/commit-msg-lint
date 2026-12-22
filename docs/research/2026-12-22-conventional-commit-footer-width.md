# Conventional Commits Footer の幅制限と機械処理

**調査日:** 2026-12-22

Conventional Commits (CC) の Footer に本文と同じ幅制限を適用すべきかを、CC 仕様、Git・commitlint
の実装、Angular・Vue・Node の方針と履歴で調べた。履歴の頻度は限定標本の観測であり、採用率の推定には使わない。

## 結論

- CC 1.0.0 は Footer の値に空白と改行を認め、次の有効な Footer token/separator までを値とする。Body
  は自由形式であり、Body と Footer
  のどちらにも幅や折り返し桁を規定しない。したがって、同じ幅を適用するのは追加の書式方針であり、Footer
  全体を一行として扱ったり、値を結合して長さを測ったりする根拠はない。[^cc]
- CC 仕様が意味を定める Footer は `BREAKING CHANGE`（同義の `BREAKING-CHANGE`）であり、`!`
  だけでも破壊的変更を示せる。一方、「意味を定めたのは BREAKING CHANGE だけ」ということと、「機械処理される Footer
  はそれだけ」ということは別である。[^cc]
- `Co-authored-by: …` は CC の一般 token/value 構文にも合い、GitHub は著者帰属に使う。CC
  固有の意味ではないが、実際に機械処理される別種の Footer
  であり、名前とアカウントに結び付いたメールアドレスを一行に含める。[^github]
- Git trailer は重要な機械処理経路の一つだが、あらゆる CC Footer の主要処理系とは言えない。Git の trailer 抽出は汎用的な
  ASCII key と既定の `:` 区切りを扱う。CC 固有の BREAKING CHANGE 解析、GitHub の issue-closing keywords
  や共同著者帰属はそれぞれ別の処理である。[^git][^cc]
- 推奨は、Footer を幅検査から一律に除外することでも、すべての値を自由形式の prose
  とみなして同じ強さで拒否することでもない。説明文は**物理行ごと**に本文と同じ表示幅方針で検査できる。識別子・URL・著者情報などの構造化行は、キー別の例外または
  warning とする余地を残す。幅は CC の構文要件ではないため、72
  桁を必須にするかは本ツールの方針として明示すべきである。本リポジトリの設計原則に照らすと、幅が推奨にとどまるなら
  warning とし、error は明示した必須方針に限るのが適切である。[^design]

## 構文・意味・処理系は別の層

### Conventional Commits

仕様 §8–10 は Footer token を単語とし、値の区切りを `: ` または ` #` とする。token 内の空白は `-` に置き換える。ただし
`BREAKING CHANGE` は例外である。値は空白と改行を含められ、次の有効な token/separator を見つけるまで続く。§11–16 は
`BREAKING CHANGE:` と `BREAKING-CHANGE:` の意味を定め、`!` も破壊的変更のマーカーとして認める。§8 はその他の Footer も
Git trailer に似た慣例で追加できるとするが、その意味や処理は定めない。仕様にある `Reviewed-by: Z` と `Refs: #123`
は例であり、それぞれの運用上の意味を保証する定義ではない。[^cc]

よって `Co-authored-by: Name <email>` は token/value の**構文上**は CC Footer にできるが、共同著者という意味は GitHub
側の慣例・機能に由来する。`Fixes #123` も CC の `token #value` 形式に合うが、既定 Git trailer の `key:value`
とは異なる。GitHub は issue-closing keyword として `Fixes #123`
を扱う。構文が似ていることは、同一のパーサーや意味を持つ証拠ではない。[^cc][^github-close]

### Git trailers

Git の `git interpret-trailers` は、ASCII 英数字とハイフンからなる key と区切りを持つ trailer block
を末尾から抽出・編集する汎用機能である。既定では `:` を使い、混在した末尾ブロックの認識には Git が生成するか設定された
key を anchor として使う。値の複数行継続は、後続行を空白で始める RFC 822 型の folding である。`--unfold` / `--parse`
はこの値を一行に畳み、機械処理しやすい形で出力する。[^git]

この形式は CC Footer と重なるが同一ではない。たとえば `BREAKING CHANGE:` は空白入り token のため Git の通常 key
にはならない。`BREAKING-CHANGE:` は Git の key 構文にも合うが、Git が CC
と同じ破壊的変更の意味に正規化するわけではない。CC は値の継続にインデントを要求しないのに対し、Git trailer
は継続行を空白で始める。CC の `Fixes #123` も Git の既定 `:` trailer ではない。[^cc][^git]

個別プロジェクトやサービスは trailer を別途処理する。Linux の投稿ガイドは `Fixes:`
を対象コミットへの参照として使い、スクリプトによる解析を簡単にするため 75 桁で折り返さず、一行に保つよう明示する。また
`Closes:` は対応する issue tracker や mailing-list bot が処理する場合があると記す。これは Git
の汎用構文だけでなく、キーごとの downstream 処理が幅方針を左右する例である。[^linux]

## Linter とプロジェクト方針の証拠

- commitlint の `config-conventional` は `conventional-changelog-conventionalcommits` parser preset を指定し、Body と
  Footer の行長をそれぞれ 100 文字で error にする。Footer ルールは `parsed.footer` 全体の各行に max-line-length
  を適用する実装で、改行を一行に連結してはいない。URL を含む行は長さ検査の例外である。これは一つの CC lint
  方針の実例であり、CC 仕様が 100 桁を要求するわけではない。[^commitlint]
- Angular のガイドは Footer に `BREAKING CHANGE` や `DEPRECATED`
  の短い要約と、空行の後の詳細・移行手順を置く例を示す。実コミット
  [ad37f52c](https://github.com/angular/angular/commit/ad37f52c1212164c51ffcc533067af05c2c33c89) も、BREAKING CHANGE
  の値を複数の**非インデント行**に続けている。CC と同様に、値を物理行に分けて記述する実例である。[^angular]
- Vue のガイドは `BREAKING CHANGE` による changelog 掲載と issue-closing footer を記し、`scripts/verify-commit.js` は
  commit-msg hook で Header 形式を検査する。一方、そのスクリプトに Footer 幅検査はない。これは Footer
  の意味や全プロジェクトに共通する width policy を示すものではない。[^vue]
- Node の CI は PR の最初の commit message を `core-validate-commit@6.0.0` に渡して検査する。ワークフローの存在だけから
  Footer の幅制約や trailer 処理を推定することはできない。[^node]

これらの一次資料からは、CC 用の release/lint 処理、Git の trailer 機能、GitHub や Linux
のキー固有処理が併存すると分かる。「機械は主に Git trailers を使う」という全体的な優先順位は確認できなかった。CC
の説明自体が changelog・SemVer 判定などの自動化を目的に掲げる一方、他の Footer
の処理は各ツールやホストに委ねている。[^cc][^git][^linux][^github]

## クローン履歴の限定観測

### 方法

履歴標本に使った `../_sample-repos/angular`、`commitlint`、`vue` のクローンで `git rev-parse --is-shallow-repository`
を確認し、いずれも `false` だった。各 `HEAD` から `git log --no-merges -5000` を実行した。既定の `git log`
順であり、無作為抽出でも first-parent 限定でもない。commitlint は reachable な全 3,639
非マージコミットを含む。他の二つは reachable な履歴の先頭から 5,000 非マージコミットを対象にした。Node
は履歴頻度の標本に含めず、CI 設定だけを確認した。

「CC 形式」は Header が `<type>(<scope>)!?: <subject>`
に似るという単純な形状判定であり、仕様適合性の完全なパース結果ではない。BREAKING CHANGE
数は、大文字・小文字を区別せず、空行直後に現れる `BREAKING CHANGE:` / `BREAKING-CHANGE:` 候補を数えた。後続の token
らしい行までに非空の続きがあれば複数行候補とした。共同著者行数は空行直後の `Co-authored-by:` 行であり、GitHub
がその行を処理したという履歴だけからの推定ではない。長さは物理行の文字数であり、East Asian Width
による表示桁数ではない。特に非 ASCII の prose について 72 文字と 72
表示桁は一致しない。曖昧な候補や、履歴の外への一般化を避けるため、以下は観測数として読む。[^sample]

| クローン / 固定 HEAD | 非マージ標本 / CC 形状 Header | BREAKING 候補メッセージ（複数行候補 / 72 字超の物理行数） | 空行後の `Co-authored-by` 候補行（72 字超） |
| --- | ---: | ---: | ---: |
| [Angular `63fa515e`](https://github.com/angular/angular/commit/63fa515ec74cb3690c2c48587d627c0c3120d0f0) | 5,000 / 4,932 | 29（11 / 26） | 42（1） |
| [commitlint `0022ebf9`](https://github.com/conventional-changelog/commitlint/commit/0022ebf9b483ffeaf2aa9e7c2df289523d31e766) | 3,639 / 3,373 | 17（12 / 4） | 2,079（1,100） |
| [Vue `5cef53d1`](https://github.com/vuejs/core/commit/5cef53d1a8de26cde91e4d2ee0ac26104875679e) | 5,000 / 4,972 | 7（5 / 6） | 570（512） |

具体例も機械カウントとは別に確認した。Angular の前記コミットは BREAKING CHANGE の詳細を複数行にする。commitlint の
[ac2b3f4a](https://github.com/conventional-changelog/commitlint/commit/ac2b3f4a947670e46af9a738881ba14158f0987a) は
BREAKING CHANGE の後に複数行の説明を置き、末尾に `Co-authored-by:` を持つ。Vue の
[79b8a090](https://github.com/vuejs/core/commit/79b8a0905bf363bf82edd2096fef10c3db6d9c3c) は BREAKING CHANGE 値を 309
文字相当の一行で保存している。これらは「値を複数行にできる」ことと「プロジェクト履歴で必ず折り返す」ことが別だと示す。[^examples]

さらに、標本内の `Co-authored-by` 行は commitlint 2,079 行中 1,100 行、Vue 570 行中 512 行が 72 文字を超えた。例として
commitlint の HEAD commit は、GitHub の `renovate[bot]` 用 no-reply address を含む 79 文字の行を持つ。GitHub は各
co-author の名前とアカウントに関連付いたメールアドレスを trailer に置くよう案内しているため、この種の構造化行を prose
と同様に機械的に折り返すのは危険である。これは選んだクローンと期間の傾向であり、全 CC
利用者の頻度ではない。[^github][^sample]

### 標本の限界

履歴は現在のローカル `HEAD` から到達するコミットである。Angular は 39,508 reachable commits 中の 5,000 件、commitlint は
3,642 中の全 3,639 非マージ件、Vue は 7,351 中の 5,000
件を対象とした。標本期間は各プロジェクトで異なり、bot、squash、プロジェクト独自の Footer
規約に偏る。非マージ限定も履歴全体を代表しない。CC 形状 Header の件数、Footer 候補の数、幅超過はいずれも adoption
rate、各ツールが実際に動いた回数、または拒否率を意味しない。[^sample]

## 本ツールへの含意

1. `body-max-width` と `footer-max-width` は意味上別のセクションに適用し、CC の複数行 Footer
   値を一つの論理行に潰さない。説明文の改行後の物理行も検査対象にできる。BREAKING CHANGE だけを例外扱いする必要はない。
2. `Co-authored-by`、`Signed-off-by`、`Fixes:`、URL などは prose と異なる処理契約を持ち得る。既知 key
   ごとの例外、warning、または設定可能な policy を検討し、未知 key も含め全 Footer に一律の強い拒否をする場合はそれを CC
   の要件でなく本ツールの追加方針と説明する。
3. CC の構文受け入れと width policy を混同しない。Git trailer パーサーの folding 規則を CC
   に持ち込まず、構造化された一行 trailer を自動で折り返すことも避ける。幅が推奨にとどまるなら warning を使い、error
   は明示した必須方針に限るのが妥当である。[^design][^cc][^git]

## 出典

[^cc]: Conventional Commits 1.0.0、Summary、§6–16、Examples、Why Use Conventional Commits:
    <https://www.conventionalcommits.org/en/v1.0.0/>
[^github]: GitHub Docs, Creating a commit with multiple authors:
    <https://docs.github.com/en/pull-requests/committing-changes-to-your-project/creating-and-editing-commits/creating-a-commit-with-multiple-authors>
[^github-close]: GitHub Docs, Linking a pull request to an issue:
    <https://docs.github.com/en/issues/tracking-your-work-with-issues/using-issues/linking-a-pull-request-to-an-issue#linking-a-pull-request-to-an-issue-using-a-keyword>
[^git]: Git `acba8bf9753134d9bde89f94369f775838a8c5fe`:
    [`Documentation/git-interpret-trailers.adoc`](https://github.com/git/git/blob/acba8bf9753134d9bde89f94369f775838a8c5fe/Documentation/git-interpret-trailers.adoc),
    [`trailer.c`](https://github.com/git/git/blob/acba8bf9753134d9bde89f94369f775838a8c5fe/trailer.c),
    [`t/t7513-interpret-trailers.sh`](https://github.com/git/git/blob/acba8bf9753134d9bde89f94369f775838a8c5fe/t/t7513-interpret-trailers.sh).
[^linux]: Linux `9437ee8b6cf607e883b36e44bd755968daaebd48`, `Documentation/process/submitting-patches.rst`:
    <https://github.com/torvalds/linux/blob/9437ee8b6cf607e883b36e44bd755968daaebd48/Documentation/process/submitting-patches.rst>
[^commitlint]: commitlint `0022ebf9b483ffeaf2aa9e7c2df289523d31e766`:
    [`config-conventional/src/index.ts`](https://github.com/conventional-changelog/commitlint/blob/0022ebf9b483ffeaf2aa9e7c2df289523d31e766/%40commitlint/config-conventional/src/index.ts),
    [`footer-max-line-length.ts`](https://github.com/conventional-changelog/commitlint/blob/0022ebf9b483ffeaf2aa9e7c2df289523d31e766/%40commitlint/rules/src/footer-max-line-length.ts),
    [`max-line-length.ts`](https://github.com/conventional-changelog/commitlint/blob/0022ebf9b483ffeaf2aa9e7c2df289523d31e766/%40commitlint/ensure/src/max-line-length.ts),
    [`parse/src/index.ts`](https://github.com/conventional-changelog/commitlint/blob/0022ebf9b483ffeaf2aa9e7c2df289523d31e766/%40commitlint/parse/src/index.ts).
[^angular]: Angular `63fa515ec74cb3690c2c48587d627c0c3120d0f0`:
    [`contributing-docs/commit-message-guidelines.md`](https://github.com/angular/angular/blob/63fa515ec74cb3690c2c48587d627c0c3120d0f0/contributing-docs/commit-message-guidelines.md),
    [`.github/workflows/pr.yml`](https://github.com/angular/angular/blob/63fa515ec74cb3690c2c48587d627c0c3120d0f0/.github/workflows/pr.yml).
[^vue]: Vue `5cef53d1a8de26cde91e4d2ee0ac26104875679e`:
    [`.github/commit-convention.md`](https://github.com/vuejs/core/blob/5cef53d1a8de26cde91e4d2ee0ac26104875679e/.github/commit-convention.md),
    [`scripts/verify-commit.js`](https://github.com/vuejs/core/blob/5cef53d1a8de26cde91e4d2ee0ac26104875679e/scripts/verify-commit.js).
[^node]: Node `2cf1e92e293ae796f8a304767690fbacbb8f2d54`, `.github/workflows/commit-lint.yml`:
    <https://github.com/nodejs/node/blob/2cf1e92e293ae796f8a304767690fbacbb8f2d54/.github/workflows/commit-lint.yml>
[^design]: 本リポジトリ
    [`docs/design-principles.md`](../design-principles.md)、[`docs/references/lint-rules.md`](../references/lint-rules.md)。
[^sample]: 履歴標本に使った各クローンの `--is-shallow-repository` は `false`。サンプルは
    `git log --no-merges -5000`。固定 `HEAD` は Angular `63fa515ec74cb3690c2c48587d627c0c3120d0f0`、commitlint
    `0022ebf9b483ffeaf2aa9e7c2df289523d31e766`、Vue `5cef53d1a8de26cde91e4d2ee0ac26104875679e`。Node の CI 出典は
    `2cf1e92e293ae796f8a304767690fbacbb8f2d54`。
[^examples]: Angular
    [`ad37f52c`](https://github.com/angular/angular/commit/ad37f52c1212164c51ffcc533067af05c2c33c89)、commitlint
    [`ac2b3f4a`](https://github.com/conventional-changelog/commitlint/commit/ac2b3f4a947670e46af9a738881ba14158f0987a)、Vue
    [`79b8a090`](https://github.com/vuejs/core/commit/79b8a0905bf363bf82edd2096fef10c3db6d9c3c)。
