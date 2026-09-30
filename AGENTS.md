## CodeGraph

If `.codegraph/` exists, use `codegraph explore` or the CodeGraph MCP tool before
grep/find or reading source to understand or locate code. Do not create an index
unless requested.

## 网页发布

本项目正式网页是 https://liuyanghejerry.github.io/open-pokefirered/ 。
用户要求部署、上线或更新网页时，默认更新这个 GitHub Pages 站点，不要以
localhost 预览代替部署，也不要重新询问平台。用户已授权后续按需主动发起此流程：
已授权任务需要更新网页时可以直接执行；普通代码改动不自动发布，每次发布说明原因。

使用 `make -C firered/crates/firered-web deploy`，具体流程与失败排查见
`firered/crates/firered-web/README.md`。仅检查构建用 `deploy-check`。
脚本发布当前工作树的 release 到 `gh-pages`，等待构建并校验线上产物；结束后用
浏览器检查标题画面、FPS、键盘响应及加载错误。报告正式地址与验证结果。
部署不应自动提交其他人的在途工作、修改存档、切换当前工作树分支、强推或修改仓库可见性。
