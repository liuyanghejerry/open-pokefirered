#!/usr/bin/env python3
"""mgba_client.py — mGBA socket 桥（tools/mgba/bridge.lua）的驱动端。

用法:
  python3 mgba_client.py --exec "wait 600" [--exec "shot /abs/x.png" ...]
  python3 mgba_client.py --script FILE          # 与我方 --script 同语法
  python3 mgba_client.py --status               # 查帧号/保存块指针

协议: 每发一行命令，收一行 JSON 响应。连接建立时服务端先发 "bridge ready"。
"""

import argparse
import json
import socket
import sys

HOST = "127.0.0.1"
PORT = 8890


def read_line(sock):
    buf = b""
    while not buf.endswith(b"\n"):
        chunk = sock.recv(65536)
        if not chunk:
            raise ConnectionError("bridge closed connection")
        buf += chunk
        if b"\n" not in buf:
            continue
    line, _, rest = buf.partition(b"\n")
    # 保险：把多读的部分放回不了 recv 流——这里假定响应行不粘连
    # （命令串行发送、一问一答，服务端逐行处理，实际不会粘连）
    del rest
    return line.decode("utf-8", "replace")


def main():
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--exec", dest="cmds", action="append", default=[],
                    help="单条命令，可重复")
    ap.add_argument("--script", type=str, default=None,
                    help="脚本文件（# 注释/空行忽略，同我方 --script 语法）")
    ap.add_argument("--host", default=HOST)
    ap.add_argument("--port", type=int, default=PORT)
    args = ap.parse_args()

    lines = list(args.cmds)
    if args.script:
        with open(args.script, "r", encoding="utf-8") as f:
            for raw in f:
                t = raw.strip()
                if t and not t.startswith("#"):
                    lines.append(t)
    if not lines:
        ap.error("需要 --exec 或 --script")

    sock = socket.create_connection((args.host, args.port), timeout=10)
    sock.settimeout(180)  # wait 10000 帧 ≈ 2.8 分钟，留足余量
    banner = read_line(sock)
    if banner != "bridge ready":
        print(f"warning: unexpected banner: {banner!r}", file=sys.stderr)

    rc = 0
    try:
        for line in lines:
            sock.sendall((line + "\n").encode("utf-8"))
            resp = json.loads(read_line(sock))
            if resp.get("ok"):
                rec = resp.get("rec")
                if rec is not None:
                    st = rec.get("st")
                    brief = ""
                    if st:
                        brief = (f" map={st.get('map')} px={st.get('px')},"
                                 f"{st.get('py')} x={st.get('x')},{st.get('y')}")
                    print(f"[f{rec.get('f')}] {line} ->{brief}")
                elif "hex" in resp:
                    h = resp["hex"]
                    print(f"{line} -> {h} ({len(h) // 2}B)")
                elif "frame" in resp:
                    print(f"{line} -> frame={resp['frame']} rom={resp.get('rom')!r} "
                          f"save1={resp.get('save1')}")
                elif "frames" in resp:
                    print(f"{line} -> done ({resp['frames']} frames)")
                else:
                    print(f"{line} -> ok")
            else:
                print(f"{line} -> ERROR: {resp.get('err')}", file=sys.stderr)
                rc = 1
    finally:
        sock.close()
    sys.exit(rc)


if __name__ == "__main__":
    main()
