## CodeGraph

If `.codegraph/` exists, use `codegraph explore` or the CodeGraph MCP tool before
grep/find or reading source to understand or locate code. Do not create an index
unless requested.

## 网页发布

本项目正式网页是 https://liuyanghejerry.github.io/open-pokefirered/ 。
功能开发、材质调整和问题修复默认使用本地 dev server 预览与验证：
`make -C firered/crates/firered-web serve`，城都入口为
http://127.0.0.1:8080/?mode=johto 。不要为每次修改自动部署远端。

用户明确要求部署、上线或更新远端正式网页时，默认更新这个 GitHub Pages
站点，不要以 localhost 预览代替部署，也不要重新询问平台。每次发布说明原因。

使用 `make -C firered/crates/firered-web deploy`，具体流程与失败排查见
`firered/crates/firered-web/README.md`。仅检查构建用 `deploy-check`。
脚本发布当前工作树的 release 到 `gh-pages`，等待构建并校验线上产物；结束后用
浏览器检查标题画面、FPS、键盘响应及加载错误。报告正式地址与验证结果。
部署不应自动提交其他人的在途工作、修改存档、切换当前工作树分支、强推或修改仓库可见性。
