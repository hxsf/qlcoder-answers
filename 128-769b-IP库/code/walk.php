<?php
$fd = fopen(__DIR__ . '/../question/ip.data', 'rb');
$counts = [242 => 0, 29 => 0, 133 => 0, 75 => 0];
while (($record = fread($fd, 5)) !== '') {
    if ($record === false || strlen($record) !== 5) {
        throw new RuntimeException('无法读取完整的 5 字节地址段');
    }
    $city = (ord($record[2]) << 8) | ord($record[3]);
    if (isset($counts[$city])) {
        $counts[$city] += 256;
    }
}
fclose($fd);
echo implode(',', $counts), PHP_EOL;
