#!/bin/sh
curl --fail --silent --show-error --max-filesize 512 --max-time 20 \
  --range 12345678901-12345678999 https://qlcoder.app/download/hugefile
