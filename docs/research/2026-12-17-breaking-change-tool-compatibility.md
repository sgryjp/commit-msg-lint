# Breaking-change marker とツール連携の調査

調査日: 2026-12-17

#43 の議論に伴い、利用者から提供された調査案を手掛かりに、マーカー規約とツールの一次資料を確認した。
以下は確認時点の資料に基づく。`master` や `main` を指すリンクの内容は変わり得る。
各ツールのバージョン、プリセット、設定が異なれば、同じメッセージでも結果は変わる。
このメモは、調査案のルールや本プロジェクトの未決の仕様を採用するものではない。

## 規約と lint ツール

- [Conventional Commits 1.0.0](https://www.conventionalcommits.org/en/v1.0.0/#specification) は、
  header の `!` または breaking-change footer を認め、`BREAKING-CHANGE` を
  `BREAKING CHANGE` と同義の footer token としている。
- [Angular のガイドライン](https://github.com/angular/angular/blob/main/contributing-docs/commit-message-guidelines.md)
  は `!` を含まない header 形式と、破壊的変更の要約・空行・移行手順を含む詳細からなる
  `BREAKING CHANGE:` 節を示している。
- [Open edX OEP-51](https://docs.openedx.org/projects/openedx-proposals/en/latest/best-practices/oep-0051-bp-conventional-commits.html)
  は破壊的変更の type に `!` を付けるよう定め、詳細と `BREAKING CHANGE` footer の記載を推奨している。
- [commitlint のルール](https://commitlint.js.org/reference/rules.html#breaking-change-exclamation-mark)には、
  `!` と breaking-change footer の両方またはどちらもないことを検査する
  `breaking-change-exclamation-mark` がある。
  [config-angular](https://github.com/conventional-changelog/commitlint/blob/master/%40commitlint/config-angular/index.js)
  は別のルール `subject-exclamation-mark` で `!` を禁止している。

## リリースツールとパーサー

- [semantic-release の commit-analyzer](https://github.com/semantic-release/commit-analyzer#configuration) は、
  既定の preset として `angular` を挙げ、`parserOpts` などによる変更も許している。
  [Angular preset のパーサー設定](https://github.com/conventional-changelog/conventional-changelog/blob/master/packages/conventional-changelog-angular/src/parser.js)
  の header パターンは `!` を含まず、note keyword は `BREAKING CHANGE` である。
  これに対し [conventionalcommits preset](https://github.com/conventional-changelog/conventional-changelog/blob/master/packages/conventional-changelog-conventionalcommits/src/parser.js)
  は `!` を含む header パターンと breaking header パターンを指定する。
  [commit-analyzer の既定リリースルール](https://github.com/semantic-release/commit-analyzer/blob/master/lib/default-release-rules.js)
  は breaking を major とし、[その判定](https://github.com/semantic-release/commit-analyzer/blob/master/lib/analyze-commit.js)
  は解析結果の notes を参照する。したがって、`!` だけを使用する場合は、
  使用中の preset・設定で破壊的変更として検出されることを確認する必要がある。
- [git-conventional 1.1.0 の実装](https://docs.rs/crate/git-conventional/1.1.0/source/src/commit.rs)
  は `BREAKING CHANGE` と `BREAKING-CHANGE` に完全一致する footer を探し、
  最初に見つかった説明を採用する。footer がなく `!` がある場合は subject を説明に使う。
  大文字・小文字を区別しない認識とは結果が異なり得る。
  [release-plz のドキュメント](https://release-plz.dev/docs/changelog/format)は
  git-cliff を使う changelog と breaking-change 情報を説明している。
- [release-please の README](https://github.com/googleapis/release-please) は
  `feat!:` などを major に対応する破壊的変更として説明し、`BREAKING-CHANGE:` の例も示している。
- [Cocogitto のガイド](https://docs.cocogitto.io/guide/bump.html)は、
  `!` または `BREAKING CHANGE:` footer による破壊的変更と、バージョン更新への影響を説明している。

これらの差は、linter の内部解析を分離すること自体の不具合ではない。
ただし、linter がマーカーを受け入れたことは、別ツールが同じ変更を同じように扱う保証にはならない。

## 将来のフォローアップ

- 各ツールのバージョン・プリセット・設定ごとに、`!` のみ、footer のみ、両方、
  空白／ハイフン表記、複数行と大小文字を同じ実例で検証する。
- semantic-release、conventional-changelog、commitlint、release-please、
  git-conventional／git-cliff／release-plz、Cocogitto、Commitizen などとの連携を念頭に、
  プロジェクトの方針に応じた設定例と注意点を示す導入ガイドを検討する。
  Commitizen と各ツールの細かなパーサー動作は、そのガイド作成時に改めて一次資料で確認する。
