# GitHub の `on-behalf-of` Trailer と大文字・小文字

**調査日:** 2026-12-16  
**調査範囲:** GitHub.com の組織への帰属表示機能、Git の一般 trailer 構文、公開コミット履歴。Web 検索・取得には `ketch`
を使い、GitHub Docs・GitHub Changelog・Git のマニュアルとソースを一次資料として照合した。

## 結論

`On-behalf-of:` のように最初の `O` を大文字にしても問題にならない可能性が高い。根拠は、GitHub が機能を発表した 2019
年の公式 Changelog 自身が、入力する Trailer を `On-behalf-of: @ORG <ORG CONTACT EMAIL>`
と明記していたことだ。これは単に大文字の公開コミットが存在するという観察より強い根拠であり、少なくとも当時の GitHub
はこの綴りを有効な形式として案内していた[^changelog]。

ただし、現在の GitHub Docs が示す形式は一貫して小文字の `on-behalf-of:`
であり、大小文字の許容範囲やパーサーの大小文字判定を明示していない[^github-docs]。したがって、**新しく作る場合は現行ドキュメントどおり小文字を使う**のが最も保守的である。大文字の
`On-behalf-of:` が必ず現在も同じように処理されるとする、現行の仕様保証や公開実装ソースは確認できなかった。

## GitHub の機能と要件

GitHub Docs は、組織への帰属表示には署名済みコミットの末尾に `on-behalf-of: @org <name@organization.com>`
を置くよう案内し、条件を満たせばコミットに組織のバッジが表示されると説明する。利用者は指定した組織のメンバーでなければならず、コミットメールと組織メールのドメインも組織による検証が必要である。GitHub
Enterprise Server ではこの機能を利用できない[^github-docs]。

現行ドキュメントの例は小文字だが、2019 年の GitHub 公式 Changelog は、同機能の導入時に形式を
**`On-behalf-of: @ORG <ORG CONTACT EMAIL>`** と明記している。大文字始まりの形を GitHub
が当時の有効な入力形式として紹介した一次資料である[^changelog]。

GitHub の公開 REST API「Get a
commit」はコミットメッセージと署名検証情報を返すが、組織帰属トレーラーの専用パース結果を返す仕様は示していない[^rest-api]。そのため、API
の `verification.verified` は署名状態の確認には使えるものの、それ単独では `on-behalf-of`
の認識・バッジ表示を確認できない。公開資料で機能の結果を直接確かめるなら、GitHub
のコミットページに組織バッジが実際に表示されるかを見るのが適切である。

## 公開コミットで確認した表記

GitHub のコミット検索と公開 `.patch` を確認した。以下は、公開コミットメッセージ本文に現れる実際の綴りである。GitHub
がそれぞれを組織帰属として処理した証拠とは区別する必要がある。

| リポジトリ・コミット | メッセージ中の正確な表記 | 観察上の注意 |
| --- | --- | --- |
| [openmcp-project/service-provider-crossplane `b0c6085`](https://github.com/openmcp-project/service-provider-crossplane/commit/b0c6085c5b6a0a0f964d050f8725c527996b5791) | `On-behalf-of: @SAP nico.andres@sap.com` | コミット本文の複数の箇所に同じ大文字始まりの行がある。各変更ブロック内にあり、その後に `Signed-off-by` が続く。 |
| [openmcp-project/extensibility-utils `f55de1b`](https://github.com/openmcp-project/extensibility-utils/commit/f55de1b1adb91026a7e33b3fcc8553808c72e6ae) | `On-behalf-of: @SAP nico.andres@sap.com` | 複数の変更ブロックで同じ表記を確認した。各ブロックでは `Signed-off-by` も記載されている。 |
| [platform-mesh/architecture `f18b190`](https://github.com/platform-mesh/architecture/commit/f18b19008e251c3ef398be19ce4fc27007384910) | `On-behalf-of: SAP aleh.yarshou@sap.com` | 大文字始まりの実例だが、公式の `@org <email>` 例とは値の書式も異なる。 |

これらは「大文字始まりの文字列が公の GitHub コミットに保存されている」ことを示す。ただし、3
件とも現在の公式例と異なり、メールアドレスを山括弧で囲んでいない。また、最初の 2 件の行は変更ブロック内にあり、その後に
`Signed-off-by` が続く。コミットページ上の組織メンションへのリンクや Trailer
の記載だけでは、専用の帰属バッジが発生したと断定できない。よって、**公開履歴に大文字表記があること自体を、現在の GitHub パーサーの大文字小文字非依存性の証明には使わない**。

## Git の trailer 構文との切り分け

Git の `git interpret-trailers` マニュアルでは、Trailer のキーは ASCII
英数字とハイフンからなるとされる。大文字・小文字を統一する規則は書かれていない[^git-manual]。Git 2.54.0（Apple
Git-157）で件名と空行の後に次の両方を置いて `git interpret-trailers --parse` を実行すると、出力には双方が現れた。

```text
On-behalf-of: @org <team@example.com>
on-behalf-of: @org <team@example.com>
```

これは Git の一般 Trailer として両方の形を構文解析できた観察に過ぎず、GitHub
の組織帰属機能で同じ結果になることは示さない。Git の `trailer.c` にはキー照合などで `strncasecmp` / `strcasecmp`
を使う箇所があるが、それも GitHub のサーバー実装ではない[^git-source]。

一般的な Trailer では `Signed-off-by:`、`Reviewed-by:`、GitHub の共同著者用 `Co-authored-by:`
のように、先頭を大文字にする形が広く見られる。一方、現行 GitHub Docs が組織帰属に指定するキーは全小文字の
`on-behalf-of:` である。キーの見た目に関する慣例と、サービス固有のキー名・パーサーの大文字小文字判定は別の話である。Git
の汎用構文にも、全 Trailer キーを先頭大文字にすべきという規定はない[^github-docs][^git-manual]。

## 追加で有効な確認方法

厳密な動作確認が必要な場合は、GitHub
の条件を満たすメンバー・検証済みドメイン・署名鍵を使い、テスト用リポジトリで小文字版と大文字始まり版を別々の新規コミットとして
push
する。同一アカウント・同一組織・同一メール条件で比較し、各コミットページに期待する組織バッジが出るかを確認する。コミットメッセージの変更は署名対象を変えるため、既存コミットを編集して比較せず、それぞれ作成時に正しい署名を付けるべきである[^github-docs][^rest-api]。

検証時は、表記以外の条件をそろえる。具体的には、Trailer をコミットメッセージ末尾に置くこと、署名が GitHub
により検証されること、コミッターが対象組織に所属すること、両方のメールドメインが検証済みであることを確認する。バッジが出ない場合、綴り以外の条件を除外しなければ、大文字小文字の失敗とは判断できない[^github-docs]。

## 信頼度と限界

- **高い信頼度:** 現行 GitHub Docs は小文字 `on-behalf-of:` を正式な手順として示している。また 2019 年の GitHub 公式
  Changelog は `On-behalf-of:` を導入時の形式として明示している[^github-docs][^changelog]。
- **中程度の信頼度:** `On-behalf-of:` の先頭大文字が、現在の GitHub.com でも機能する可能性は高い。GitHub
  自身が過去にその表記を案内していたためである。ただし、公開一次資料から現在のパーサーの実装・互換性保証までは確認できない。
- **未確認:** GitHub が `ON-BEHALF-OF:`
  など他の大文字小文字パターンも受け入れるか、組織バッジが表示されていない各公開例が実際に機能したかは確認していない。公開
  `.patch`
  からはコミットオブジェクトのメッセージを確認できるが、メンバー資格やドメイン検証、サービス側の帰属結果をすべて判定できるわけではない。
- **範囲:** GitHub
  の非公開サーバー実装にはアクセスしていない。現行ドキュメントに大小文字の仕様記述がないことから、パーサーが厳密一致とも大小文字非依存とも断定していない。

## 出典

[^github-docs]: GitHub Docs,
    [Creating a commit with multiple authors or on behalf of an organization](https://docs.github.com/en/pull-requests/how-tos/commit-changes/creating-a-commit-with-multiple-authors)（現行の小文字例、要件、バッジ、GitHub
    Enterprise Server の制約）。
[^changelog]: GitHub Changelog,
    [Creating a commit on behalf of an organization](https://github.blog/changelog/2019-03-15-creating-a-commit-on-behalf-of-an-organization/)（2019-03-15。`On-behalf-of:`
    の大文字始まりの形式を掲載）。
[^rest-api]: GitHub REST API,
    [Get a commit](https://docs.github.com/en/rest/commits/commits#get-a-commit)（コミットメッセージおよび署名検証オブジェクト）。
[^git-manual]: Git, [`git interpret-trailers`](https://git-scm.com/docs/git-interpret-trailers)（Trailer の一般構文）。
[^git-source]: Git, [`trailer.c`](https://github.com/git/git/blob/master/trailer.c)（キー照合などの実装。GitHub
    のサーバー実装ではない）。
