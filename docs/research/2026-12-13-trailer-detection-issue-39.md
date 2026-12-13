# Trailer の検出とホスティングサービスの自動処理（#39）

**調査日:** 2026-12-13

[#39](https://github.com/sgryjp/commit-msg-lint/issues/39) の既知キーの検討に向け、Git・Conventional
Commits（CC）・GitHub・GitLab の一次資料を照合した。Web 取得には `ketch` を使用した。Git
の実装は下記の固定コミットを参照する。これは観測と仕様の整理であり、既定キーや設定名の決定ではない。

## Git と CC

- Git の [`interpret-trailers` マニュアル][git] は、trailer を ASCII 英数字と `-`
  からなるキーと値の組とし、空行に続く末尾ブロックから抽出する。ブロックは「すべて trailer」か、原文では “contains at
  least one Git-generated or user-configured trailer and consists of at least 25% trailers”
  である。未知キーでも前者なら抽出できる。構文として解析できることと、混在ブロックの認識条件を満たすことは別である。
- [Git の `trailer.c`][source] では Git 生成行の固定接頭辞は正確には `Signed-off-by: ` と `(cherry picked from commit `
  である。後者はキー値 trailer ではないが混在ブロックを支える。設定された名前・キーとの照合も行い、継続行を除いた
  trailer 行数を `trailer_lines * 3 >= non_trailer_lines` と比較する。`Signed-off-by`
  以外のすべてを解析不能にする許可リストではない。`git commit -s` は sign-off を追加し、暗号署名の `-S` とは異なる
  [^commit]。
- 既定の入力区切りは `:` で、区切り前にはスペース・タブを置け、直後のスペースは必須ではない。出力の整形例 `key: value`
  と入力条件を混同しない。`trailer.separators` は区切りを変更し、`--trailer` 引数では `=` も受け付ける。`--parse` は
  `--only-trailers --only-input --unfold` の別名である。マニュアル本文の “without influencing them with any command line
  options or configuration variables” という説明は、構文・ブロック抽出で用いる設定まで無効と読むと実装と一致しない
  [git][source]。
- CC 1.0.0 §8 は Footer の区切りを **`: ` または ` #`**
  とし、値は次の有効なトークンと区切りまで改行を含められる。[仕様][cc] の `Refs: #123` と `Refs: 676104e, a215868` は CC
  自身の例であり、Git マニュアルの `Refs` の標準意味や予約キーの例ではない。Git マニュアルには
  `Acked-by:`・`Cc:`・`Reviewed-by:` を追加する例や、`Helped-by:`・`Reference-to:`・`See-also:`
  を設定する例があるが、例示は組み込みの認識条件を意味しない [git]。CC は `Refs` に issue 終了などの効果を規定しない。

| 行 | 既定の Git | CC 1.0.0 | 本ツール |
| --- | --- | --- | --- |
| `Refs: #123` | ブロック条件を満たせば抽出 | Footer 形式に合う | 末尾ブロックなら未知キーでも構文上の開始行 |
| `Refs:#123` | 同上。出力時は `Refs: #123` | `: ` ではない | 開始行として認識後、`trailer-format` を報告 |
| `Refs #123` | 既定の `:` がなく抽出しない | ` #` 区切りに合う | 通常の Trailer 開始行ではない |
| `Fixes #123` | 同上 | ` #` 区切りに合う | 同上。ホスティング側の終了パターンとは別 |

Git
の列は各行を件名と空行の後に単独で置く場合を含む構文上の比較であり、任意の位置から必ず抽出されるという意味ではない。`#`
を Git の区切りに設定した場合は結果が変わり得る [git]。実際に Git 2.54.0（Apple Git-157）を一時
HOME・システム設定無効で試すと、件名と空行の後の `prose` / `Reviewed-by: A` という混在段落は `--parse`
で空出力だが、`-c trailer.review.key=Reviewed-by` を付けると後者が出力された。`-c trailer.separators=:#` では単独の
`Refs #123` が `Refs: 123` と出力された。これは当該版の観測である。

## GitHub

- [共同著者の公式手順][gh-auth] はコミット説明の後に空行を置き、各人について `Co-authored-by: name <email>` を 1
  行書く。原文は “Add one or more `Co-authored-by` trailers to a commit message to attribute a commit to multiple
  authors.”
  である。貢献として計上するには GitHub アカウントに関連付いたメールが必要で、非公開の場合は GitHub の no-reply
  を使える。
- 同じページは署名済みコミットの `on-behalf-of: @org <name@organization.com>`
  による組織への帰属も記載する。組織メンバーであることと、コミットメール・組織メールのドメインが組織により検証済みであることが必要で、Enterprise
  Server では利用できない [gh-auth]。また、[sign-off ポリシー][gh-signoff] は有効化時に GitHub.com の Web UI
  からのコミットを自動 sign-off する機能であり、暗号署名とは別である。
- [issue の終了キーワード][gh-close] は `close` / `closes` / `closed`、`fix` / `fixes` / `fixed`、`resolve` / `resolves`
  / `resolved`。コミットメッセージの `Closes #10`、`Closes: #10` や大文字形を文書化している。他リポジトリには
  `Fixes owner/repo#100`、複数 issue
  にはそれぞれキーワードを繰り返す例を示す。コミットがデフォルトブランチにマージされると issue
  は閉じるが、そのコミットを含む PR はリンク済み PR として一覧表示されない。PR
  **説明欄**のキーワードとは別の挙動であり、説明欄の場合は PR の対象がデフォルトブランチでなければ無視される。
- `#10` などの [一般的な自動リンク][gh-links] は GitHub 上の会話について記載され、trailer キーの認識や issue
  終了の証拠ではない。同ページはプライベートリポジトリのコミット SHA
  をコミットメッセージ内で短縮リンクする条件も別に述べる。`Refs` 自体の特別な自動処理は上記資料では確認できない。

## GitLab

- [既定の issue 終了パターン][gl-close] はコミットメッセージまたは MR
  説明欄のテキストを対象とし、単一行のコミットにも使える。`Close` / `Fix` / `Resolve` の各原形・`s`・`ed`・`ing`
  形に加え、`Implement`
  の同形を挙げる。公開正規表現は語の直後のコロンを任意、後続のスペースを必須とするため、`Fixes #20` と `Fixes: #20`
  は該当するが `Fixes:#20` はその形ではない。先頭文字以外の全部大文字は列挙・正規表現から一般化しない。
- 参照はローカル `#123`、`group/project#123`、issue や work item の完全 URL 等を含む。コミットをデフォルトブランチに
  push またはマージしたとき、対象が閉じる。公式コミット例の `fixes #18, #19` は両方を閉じるが、`related to #17`
  は閉じない。これは trailer 専用の検出ではない。既存リポジトリの初回 push
  は自動終了が無効で、マージ時には終了権限も確認される。プロジェクト設定で自動終了を無効化でき、Self-Managed / Dedicated
  では管理者がパターンを変更できる [gl-close]。
- GitLab の [Commits API][gl-api] は `trailers=true` で各コミットの Git trailer を解析し、`trailers` と全値を含む
  `extended_trailers` を返す。これはキーごとの自動処理を意味しない。[changelog 生成][gl-changelog] は既定で `Changelog`
  trailer の値を分類に使い、使用キーを変更できる。生成を実行する機能であり、すべての push
  でリリースノートを更新するという記述ではない。
- GitLab の [MR コミットテンプレート][gl-template] は MR 内のコミット著者から `Co-authored-by`
  を生成でき、`Reviewed-by`・`Approved-by` もテンプレート変数として提供する。対象著者は直近 100
  コミットに限る。[提案の適用][gl-suggest] でも提案者の `Co-authored-by`
  を生成できる。これらは生成機能であり、既存コミット中の共同著者行を GitHub
  と同様に帰属表示・貢献計上すると確認できたものではない。GitLab の [Markdown 参照][gl-markdown]
  も一般的なリンクであり、それだけで `Refs` キー固有の処理を意味しない。

## 本ツールとの境界

調査時点の実装は最後の空でない段落について、全行が Trailer なら未知キーも認識し、混在時は既知キーまたは cherry-pick 行と
25% の条件を使った。当時の組み込みは `Signed-off-by` と `Co-authored-by`、追加分は暫定の `trailer.known-keys` で、ASCII
大小文字を区別せず照合した。これは混在段落を認識するための独立した集合であり、許可・必須の一覧でも Git
やサービスの自動処理一覧でもない [^implementation]。現在の組み込みキーと設定名は
[Message format](../references/message-format.md#footer-and-trailer-detection) を参照する。

Git の抽出に近い条件でも、本ツールは Git の環境設定を読まず、通常の開始行をコロン形式に限り、認識後に区切りや空値を別途
lint する。`BREAKING CHANGE` も通常 Trailer とは別に扱う
[^format]。既知キーを増やすと混在段落の認識漏れを減らせる一方、本文を Footer と誤認する可能性も増える。Git
やサービスの機能の存在だけから既定集合を確定することはできない。

[git]: https://git-scm.com/docs/git-interpret-trailers
[source]: https://github.com/git/git/blob/effcdde351a5f37d13f21ce6d2af9c61f156cfe6/trailer.c
[cc]: https://www.conventionalcommits.org/en/v1.0.0/
[gh-auth]: https://docs.github.com/en/pull-requests/committing-changes-to-your-project/creating-and-editing-commits/creating-a-commit-with-multiple-authors
[gh-signoff]: https://docs.github.com/en/repositories/managing-your-repositorys-settings-and-features/managing-repository-settings/managing-the-commit-signoff-policy-for-your-repository
[gh-close]: https://docs.github.com/en/issues/tracking-your-work-with-issues/using-issues/linking-a-pull-request-to-an-issue#linking-a-pull-request-to-an-issue-using-a-keyword
[gh-links]: https://docs.github.com/en/get-started/writing-on-github/working-with-advanced-formatting/autolinked-references-and-urls
[gl-close]: https://docs.gitlab.com/user/project/issues/managing_issues/#closing-issues-automatically
[gl-api]: https://docs.gitlab.com/api/commits/#list-repository-commits
[gl-changelog]: https://docs.gitlab.com/user/project/changelogs/
[gl-template]: https://docs.gitlab.com/user/project/merge_requests/commit_templates/
[gl-suggest]: https://docs.gitlab.com/user/project/merge_requests/reviews/suggestions/
[gl-markdown]: https://docs.gitlab.com/user/markdown/#gitlab-specific-references
[^commit]: Git, [`git commit` の `--signoff` と `--gpg-sign`](https://git-scm.com/docs/git-commit)。
[^implementation]: 本リポジトリの
    [`src/lint.rs`](../../src/lint.rs)、[`src/schema.rs`](../../src/schema.rs)、[仕様 #35](https://github.com/sgryjp/commit-msg-lint/issues/35)。
[^format]: 本リポジトリの [Message format](../references/message-format.md) と
    [Design principles](../design-principles.md)。
