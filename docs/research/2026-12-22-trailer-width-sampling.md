# トレーラーの行幅に関する推奨値

**調査日:** 2026-12-22

Conventional Commits（CC）形式を使う複数のリポジトリで、末尾の構造化トレーラーを幅別に数えた。Dependabot の著者情報と
`Co-authored-by` による帰属を分け、本文幅の根拠も確認した。履歴の頻度は選んだクローンの観測値であり、CC
利用者全体の推定ではない。

## 結論

- トレーラーの既定警告幅には、**表示幅 100 列**を勧める。72 列を超えるトレーラー候補行は標本の 16.2%
  だった。主因の一つは GitHub が共同著者表示に使う `Co-authored-by` で、Dependabot の例を含め 83
  列の行が繰り返し現れた。100 列ならこの種の行に警告を出さず、標本内の候補行の 99.35% を収める。
- **トレーラー幅のハードエラーは既定にしない**のが妥当である。100 列超は 91 行、120 列超は 4 行だったが、後者も Linux
  履歴の `Fixes:` と `Link:` であり、機械処理に必要な参照値を含む。Linux の投稿ガイドは `Fixes:` を 75
  桁の折り返し規則から明示的に除外する。キー別の例外やプロジェクト方針なしに、構造化行を prose
  と同じ理由で拒否する根拠は弱い。
- 本文の「72 列超は warning、100 列超は error」は、**設定可能な CC 向け方針としては妥当**である。commitlint の
  `config-conventional` は本文と footer の上限を 100 文字にする。ただし CC 仕様に幅制限はなく、Angular・Vue の履歴では
  100 列超の本文行数が大きく異なる。「100 が CC 全体で一般的」とは言えない。100 error
  は一つの有力な慣例を採った方針であって、仕様上の適合条件ではない。
- 本リポジトリの設計原則は、推奨幅と必須幅を warning と error に分けること、また表示幅を East Asian Width
  に基づいて測ることである。上記のトレーラー warning はその原則に合う。本文の 100 error を採用する場合も、CC
  の要件ではなく本ツールの既定方針だと明示し、利用者が上書きできる状態を保つべきである。[設計原則](../design-principles.md)
  [幅測定 ADR](../adr/0001-display-column-measurement.md)

## 仕様と一次資料

CC 1.0.0 は body を自由形式とし、改行を含めてよいと定める。Footer も複数行の値を許し、次の有効な token/separator
までを値とする。仕様は body と footer
の最大幅を定めない。[CC 1.0.0 §6–10](https://www.conventionalcommits.org/en/v1.0.0/#specification)

GitHub の共同著者機能は、`Co-authored-by: name <email>` 行を trailer として使う。GitHub
アカウントに関連するメールアドレスを使う必要があり、非公開アドレスなら GitHub の no-reply
アドレスを使うよう案内している。これは任意の prose
ではなく、名前とアカウントの帰属情報を含む構造化行である。[GitHub Docs: Creating a commit with multiple authors](https://docs.github.com/en/pull-requests/committing-changes-to-your-project/creating-and-editing-commits/creating-a-commit-with-multiple-authors)

commitlint の `config-conventional` は `body-max-line-length` と `footer-max-line-length` の両方を 100 文字で error
にする。これは CC を対象とする明確な 100 の先例だが、一つの preset であり、CC 仕様の規則ではない。さらに実装は
JavaScript の `string.length` で数え、URL
を含む行は上限検査から外す。したがって、本ツールの表示列測定と同じ尺度でもない。[設定](https://github.com/conventional-changelog/commitlint/blob/0022ebf9b483ffeaf2aa9e7c2df289523d31e766/%40commitlint/config-conventional/src/index.ts)
[URL 例外](https://github.com/conventional-changelog/commitlint/blob/0022ebf9b483ffeaf2aa9e7c2df289523d31e766/%40commitlint/ensure/src/max-line-length.ts)
[文字数実装](https://github.com/conventional-changelog/commitlint/blob/0022ebf9b483ffeaf2aa9e7c2df289523d31e766/%40commitlint/ensure/src/max-length.ts)

Linux の投稿ガイドは説明本文を 75 列で折り返す一方、`Fixes:` 行はスクリプトで解析しやすいよう一行のままにし、75
列の折り返し規則から除く。`Link:` と `Closes:` も URL
を参照するタグとして説明する。これは一つの明示的なプロジェクト方針であり、全 CC
プロジェクトに一般化はできない。[Linux `submitting-patches.rst`](https://github.com/torvalds/linux/blob/9437ee8b6cf607e883b36e44bd755968daaebd48/Documentation/process/submitting-patches.rst)

他の一次資料もプロジェクトごとの境界を示す。Angular は CI で commit message を検証するが、確認したガイドと workflow に
body/footer の幅上限はない。Vue のガイドは breaking change と issue 参照を footer の用途に挙げ、検証スクリプトは header
形式を確認するが、body/footer の幅は規定しない。Node の workflow は最初の commit message を `core-validate-commit@6.0.0`
に渡す。workflow だけから、その外部 validator
の幅方針は推定できない。[Angular guide](https://github.com/angular/angular/blob/63fa515ec74cb3690c2c48587d627c0c3120d0f0/contributing-docs/commit-message-guidelines.md)
[Angular CI](https://github.com/angular/angular/blob/63fa515ec74cb3690c2c48587d627c0c3120d0f0/.github/workflows/pr.yml)
[Vue guide](https://github.com/vuejs/core/blob/5cef53d1a8de26cde91e4d2ee0ac26104875679e/.github/commit-convention.md)
[Vue validator](https://github.com/vuejs/core/blob/5cef53d1a8de26cde91e4d2ee0ac26104875679e/scripts/verify-commit.js)
[Node CI](https://github.com/nodejs/node/blob/2cf1e92e293ae796f8a304767690fbacbb8f2d54/.github/workflows/commit-lint.yml)

## 履歴標本

### 方法

`../_sample-repos` の 11 クローンを使用した。すべて `git rev-parse --is-shallow-repository` が `false` だった。各固定
HEAD から `git log --no-merges -n 1000` を取り、textlint-ja は到達可能な非マージコミット 617
件をすべて含めた。標本は無作為抽出でも first-parent 限定でもなく、Git
の既定の履歴順である。件数は揃えたが日付範囲はリポジトリごとに異なる。

再取得には次の形を使う。URL は固定 HEAD を指す commit permalink であり、HEAD の先端が動いても同じ標本を再現できる。

```sh
git -C ../_sample-repos/<repo> rev-parse --is-shallow-repository
git -C ../_sample-repos/<repo> log --no-merges -n 1000 \
  --format='%H%x00%an%x00%ae%x00%B%x00'
```

候補はメッセージ末尾から遡って見つけた末尾 trailer block の物理行である。`Token: value` 形式では、次のキー名だけを
case-insensitive
に候補とした：`Co-authored-by`、`Signed-off-by`、`Acked-by`、`Reviewed-by`、`Reviewed-on`、`Tested-by`、`Tested-on`、`Reported-by`、`Suggested-by`、`Approved-by`、`Reviewed-and-tested-by`、`Change-Id`、`Depends-on`、`Cherry-picked-from`、`Link`、`PR-URL`、`URL`、`Fixes`、`Closes`、`Resolves`、`Refs`、`Related`、`Bug`、`Issue`、`Patchwork-id`、`Based-on`、`Original-commit`、`Backport`、`Supersedes`、`See-also`、`Message-id`、`Cc`、`To`、`From`、`Commit`、`Pull-request`、`GitHub-PR`、`Cr-Commit-Position`。加えて
`Fixes #…`、`Closes #…`、`Resolves #…`、`Refs #…`、`Related #…`、`Bug #…`、`Issue #…`、`See-also #…`、`Based-on #…`
を候補にした。候補行に続く空白・タブ始まりの行も継続行として数える方法で集計したが、標本では該当する継続行はなかった。
BREAKING CHANGE の自由形式の説明はこの集計に含めない。

各候補は本リポジトリの `unicode-width 0.2.2`（Unicode 17.0.0）の `UnicodeWidthStr::width` で表示列に変換した。East Asian
Ambiguous は既定どおり 1 列とし、バイト数や Unicode scalar
数では数えていない。制限は物理行ごとに適用した。タブの端末ごとの展開、ANSI 制御列の除去、全候補でない未知の trailer key
は扱っていない。

### 候補行の分布

| クローン | 固定 HEAD | 対象コミット | 候補行 | >72 | >100 | >120 | 最大列数 |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Angular | [63fa515ec74c](https://github.com/angular/angular/commit/63fa515ec74cb3690c2c48587d627c0c3120d0f0) | 1,000 | 106 | 1 | 0 | 0 | 74 |
| commitlint | [0022ebf9b483](https://github.com/conventional-changelog/commitlint/commit/0022ebf9b483ffeaf2aa9e7c2df289523d31e766) | 1,000 | 854 | 720 | 0 | 0 | 86 |
| CPython | [5dbe2ac850b7](https://github.com/python/cpython/commit/5dbe2ac850b7b180685ed6008d5b9d459fd4934f) | 1,000 | 390 | 36 | 0 | 0 | 91 |
| Git | [acba8bf97531](https://github.com/git/git/commit/acba8bf9753134d9bde89f94369f775838a8c5fe) | 1,000 | 1,986 | 2 | 0 | 0 | 88 |
| Linux | [9437ee8b6cf6](https://github.com/torvalds/linux/commit/9437ee8b6cf607e883b36e44bd755968daaebd48) | 1,000 | 4,572 | 1,053 | 87 | 4 | 149 |
| MDN translated content | [27ad40bf29d2](https://github.com/mdn/translated-content/commit/27ad40bf29d2a34f92fb128ef38293da0f97b562) | 1,000 | 152 | 47 | 0 | 0 | 91 |
| Node.js | [2cf1e92e293a](https://github.com/nodejs/node/commit/2cf1e92e293ae796f8a304767690fbacbb8f2d54) | 1,000 | 4,522 | 105 | 2 | 0 | 115 |
| Rust | [063219d04d8b](https://github.com/rust-lang/rust/commit/063219d04d8b3428506da3d8585c0221c07ca15b) | 1,000 | 76 | 38 | 0 | 0 | 91 |
| textlint-ja | [3a9833da8962](https://github.com/textlint-ja/textlint-rule-preset-ja-technical-writing/commit/3a9833da89624f90e37f39ac1bf0fea9d0072ecc) | 617 | 102 | 44 | 0 | 0 | 87 |
| VS Code | [594f051466ea](https://github.com/microsoft/vscode/commit/594f051466eaa2b3cae09897aae5d07a8f4b7450) | 1,000 | 1,048 | 21 | 2 | 0 | 102 |
| Vue | [5cef53d1a8de](https://github.com/vuejs/core/commit/5cef53d1a8de26cde91e4d2ee0ac26104875679e) | 1,000 | 231 | 201 | 0 | 0 | 84 |
| **合計** |  | **10,617** | **14,039** | **2,268** | **91** | **4** | **149** |

72 列超は候補行の 16.2%、100 列超は 0.65%、120 列超は 0.03% である。132 列超も 4 行、160 列超は 0 行だった。
候補行の主な token 別集計は次のとおりである。

| Token | 行数 | >72 | >100 | >120 | 最大列数 |
| --- | ---: | ---: | ---: | ---: | ---: |
| `Co-authored-by` | 2,696 | 1,071 | 2 | 0 | 102 |
| `Signed-off-by` | 4,503 | 100 | 0 | 0 | 98 |
| `Reviewed-by` | 2,911 | 38 | 0 | 0 | 78 |
| `PR-URL` | 975 | 0 | 0 | 0 | 64 |
| `Fixes` | 911 | 378 | 15 | 3 | 141 |
| `Link` | 702 | 584 | 54 | 1 | 149 |
| `Cc` | 484 | 6 | 4 | 0 | 108 |
| `Refs` | 335 | 27 | 2 | 0 | 115 |
| `Closes` | 117 | 61 | 13 | 0 | 120 |
| `Reviewed-on` | 0 | 0 | 0 | 0 | — |

標本には、141 列の `Fixes:`
が対象コミットの長い件名を保持する例がある。[Linux commit `f66297be`](https://github.com/torvalds/linux/commit/f66297be665c067d2e96da9ce1c5767b587e17b7)
149 列の `Link:` URL
もある。[Linux commit `e057b808`](https://github.com/torvalds/linux/commit/e057b8082759e9dfed7a77ee1cadcd37810681c1)
Node.js には 115 列の `Refs:` URL
がある。[Node.js commit `4acb828a`](https://github.com/nodejs/node/commit/4acb828ab754769be13ee3be5722006e32c6197f) URL
やメールアドレスの値はここには転記しない。反対に `PR-URL` は 975 行を数えたが最大 64
列であり、すべてが長いわけではない。`Reviewed-on` はこの標本では見つからなかった。

### Dependabot の著者と共同著者

11 クローンの各 1,000 件（textlint-ja は 617 件）のうち、Git の author name/email に Dependabot を含むコミットは 127
件だった。別に `Co-authored-by` の値に Dependabot を含む行は 54 件あった。観測した 54 行はいずれも Git author も
Dependabot と判定されたコミットにあり、標本内に人間 author と Dependabot co-author
の組み合わせはなかった。二つの数は別のメタデータを数えており、共同著者行を著者フィールドの代用にしたり、別人の貢献数として加算したりしてはならない。

commitlint の Dependabot-authored commit には、Git author に加えて `Co-authored-by`
もある。値の個人アドレスは省略しても行全体は 83 列であり、72
列制限なら警告またはエラーになる。[commitlint commit `1bbd308e`](https://github.com/conventional-changelog/commitlint/commit/1bbd308e3a7d544d001b77eec4aeb9814d25c135)
これが「Dependabot の commit」と「GitHub が trailer から共同著者表示すること」を区別して確認できる例である。Node.js の
Dependabot commit には `PR-URL` と複数の `Reviewed-By`
があるが、これらは短い値である。[Node.js commit `668479a0`](https://github.com/nodejs/node/commit/668479a0945b355ef06ca00776a2ab93ab8e2dcd)

## 本文の 72 / 100 桁案

同じ 1,000 件（textlint-ja は全 617 件）のうち、CC 形式に似た header を持つメッセージの本文行も数えた。末尾で上記の
`Token: value` 形式と `Fixes #…` などの候補として認識した trailer block、および `BREAKING CHANGE:`
の説明を除外し、残りを空行で区切った本文として扱った。未知の footer 形式などは本文側に残り得るため、これは完全な CC
parser の結果ではない。

| クローン | CC 形状 header | 本文物理行 | >72 | >100 | >100 の本文を持つメッセージ |
| --- | ---: | ---: | ---: | ---: | ---: |
| Angular | 995 / 1,000 | 4,364 | 1,801 | 417 | 288 |
| commitlint | 956 / 1,000 | 1,674 | 210 | 2 | 2 |
| Vue | 989 / 1,000 | 439 | 22 | 3 | 3 |

commitlint の preset では 100 が明示的な error 上限であり、その標本では 100 列を超える本文行は少なかった。しかし Angular
標本では 288 メッセージに 100 列超の本文行があった。Vue は 3
メッセージだった。これらはコミット履歴の構成・期間・書き方に依存する観測であり、実際に各 upstream の CI
が各履歴をどう判定したかを示さない。したがって「100 は CC でよくある」と断定するより、「commitlint の著名な preset に
100 の先例がある」と表現する方が正確である。

## 推奨

1. 構造化トレーラーの default は、**物理行ごとに 100 表示列超で warning** とする。GitHub の no-reply アドレスを含む 83
   列前後の `Co-authored-by` を通常ケースとして通しつつ、長い参照値を可視化できる。この推奨は自由形式の
   `BREAKING CHANGE` 説明を幅集計していない。現行の `footer-max-width` が担う説明文の幅検査は、別途 `body-max-width`
   に移す案を検討している。
2. 既定では trailer 幅の error を置かない。100 列超の行をすべて不正とは扱えず、120 列 error でも標本中 4 件の Linux
   `Fixes:` / `Link:` を拒否する。error が必要なプロジェクトは、key ごとの例外や独自上限を明示する。
3. body は `>72 warning` / `>100 error` を選べる CC 向け profile としては妥当である。ただし 100
   は仕様要件ではなく、Angular
   の標本で相当数の行を拒否し得る。汎用既定にするなら、その結果を事前に履歴へ試行し、severity と threshold
   を設定可能にする。
4. trailer の URL・ハッシュ・著者行を自動で折り返さない。幅診断は保存された物理行を測る。表示幅は
   [ADR-0001](../adr/0001-display-column-measurement.md) の Unicode 幅に合わせ、byte count や UTF-16 code unit
   と混同しない。

## 標本の限界

標本は各 clone の到達可能な履歴から取った非マージコミットであり、first-parent や無作為抽出ではない。1,000
件がカバーする期間は Linux の 2026-11-12〜2026-11-26、commitlint の 2024-03-22〜2026-11-26 のように異なる。textlint-ja
は全履歴 617 件で、2016-07-10〜2026-11-23 を含む。GitHub
bot、squash、サブプロジェクト固有のタグ運用も混ざる。したがって頻度からリポジトリ外の普及率や lint
失敗率を推定できない。

候補は明示したキーの末尾 block に限る。未登録 token、途中に置かれた footer、継続行を使わない prose
は含めない。`BREAKING CHANGE` の説明も普通の trailer
ではないため幅集計から除外した。表示幅は本リポジトリと同じライブラリで計測したが、実際の端末やフォント描画を完全に再現するものではない。
