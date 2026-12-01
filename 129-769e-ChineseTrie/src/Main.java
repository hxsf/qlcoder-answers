import java.util.Arrays;
import java.util.Random;

public class Main {
    private static final int ALPHABET = 0x9fa5 - 0x4e00;
    private static final int CHAR_BITS = 15;
    private static final int WORDS = 50_000_000;

    // 单个后缀最多四个汉字。0 表示串尾，实际字符编号都从 1 开始。
    private static void generate(int words, int[] offsets, long[] suffixes) {
        Random random = new Random(10);
        for (int i = 0; i < words; i++) {
            int length = random.nextInt(4) + 2;
            int first = random.nextInt(ALPHABET);
            long suffix = 0;
            for (int j = 1; j < length; j++) {
                long letter = random.nextInt(ALPHABET) + 1;
                suffix |= letter << ((4 - j) * CHAR_BITS);
            }
            if (suffixes == null) {
                offsets[first]++;
            } else {
                suffixes[offsets[first]++] = suffix;
            }
        }
    }

    public static void main(String[] args) {
        int words = args.length == 0 ? WORDS : Integer.parseInt(args[0]);
        int[] counts = new int[ALPHABET];
        generate(words, counts, null);
        int[] ends = new int[ALPHABET];
        for (int i = 1; i < ALPHABET; i++) {
            ends[i] = ends[i - 1] + counts[i - 1];
        }
        long[] suffixes = new long[words];
        generate(words, ends, suffixes);

        int nodes = 1; // 根节点
        for (int first = 0; first < ALPHABET; first++) {
            if (counts[first] == 0) continue;
            nodes++;
            int start = ends[first] - counts[first];
            Arrays.sort(suffixes, start, ends[first]);
            long previous = 0;
            for (int i = start; i < ends[first]; i++) {
                long word = suffixes[i];
                for (int shift = 3 * CHAR_BITS; shift >= 0; shift -= CHAR_BITS) {
                    long prefix = word >>> shift;
                    if ((prefix & 0x7fff) == 0) break;
                    if (prefix != previous >>> shift) nodes++;
                }
                previous = word;
            }
        }
        System.out.println(nodes);
    }
}
