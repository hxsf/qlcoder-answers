import java.math.BigInteger;
import java.nio.charset.StandardCharsets;

class Z {
    public static void main(String[] args) {
        BigInteger p = new BigInteger("5991810554633396517767024967580894321153");
        BigInteger q = new BigInteger("6847944682037444681162770672798288913849");
        BigInteger n = p.multiply(q);
        BigInteger e = BigInteger.valueOf(65537);
        BigInteger phi = p.subtract(BigInteger.ONE).multiply(q.subtract(BigInteger.ONE));
        BigInteger d = e.modInverse(phi);
        BigInteger ciphertext = new BigInteger(
            "14a091645d307b8abd8632a1fb83f81e38c1b33d3286ca814a5742bec52c4b06d08", 16);
        byte[] message = ciphertext.modPow(d, n).toByteArray();
        System.out.println(new String(message, StandardCharsets.US_ASCII));
    }
}
