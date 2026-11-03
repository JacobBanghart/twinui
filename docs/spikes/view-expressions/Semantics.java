public class M { public static void main(String[] a) {
  for (String s : new String[]{"Ada","José","Zoë","👍🏽","👨‍👩‍👧","日本"}) System.out.println(s + ": length=" + s.length() + " codePoints=" + s.codePointCount(0, s.length()));
  for (double d : new double[]{1.0, 0.1+0.2, 1e21, 1.5e-7, Double.NaN}) System.out.println("double " + Double.toString(d));
  int x = Integer.MAX_VALUE; System.out.println("int+1 " + (x + 1));
}}
