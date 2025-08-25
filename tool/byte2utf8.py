#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
ec20_decode_sms.py

读取包含 +CMGL 头和 UCS2 十六进制内容的文件或标准输入，
将每条短信的十六进制部分解码为 UTF-8 并打印。
"""

import sys
import re

def decode_hex_to_utf8(hexstr: str) -> str:
    # 只保留 0-9 A-F a-f
    clean = re.sub(r'[^0-9A-Fa-f]', '', hexstr)
    data = bytes.fromhex(clean)
    try:
        # UCS2 是 UTF-16 BE
        return data.decode('utf-16-be')
    except UnicodeDecodeError as e:
        sys.stderr.write(f"Warning: UCS-2 BE decode failed: {e}\n")
        # 回退尝试小端
        return data.decode('utf-16-le', errors='replace')

def main():
    # 读取所有行
    if len(sys.argv) > 1:
        lines = []
        for fn in sys.argv[1:]:
            with open(fn, 'r', encoding='utf-8') as f:
                lines.extend(f.read().splitlines())
    else:
        lines = sys.stdin.read().splitlines()

    for line in lines:
        # 如果是 CMGL 头，原样打印
        if line.startswith('+CMGL:'):
            print(line)
        # 否则认为是十六进制内容并解码
        else:
            decoded = decode_hex_to_utf8(line)
            print(decoded)

if __name__ == '__main__':
    main()
