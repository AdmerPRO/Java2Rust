package test_java_code;

// Exercise variable declarations, assignments, and labeled output.
public class Variables {
    public static void main(String[] args) {
        // Integers, booleans, and strings map to their Rust equivalents.
        int a = 10;
        int b = -3;
        boolean enabled = true;
        String name = "Rust";
        String copy = name;

        System.out.println(a);
        System.out.println("a = " + a);
        System.out.println("b = " + b);
        System.out.println("enabled = " + enabled);
        System.out.println("name = " + name);
        System.out.println("copy = " + copy);
        System.out.println("a = " + a + ", b = " + b);
        System.out.println("sum = " + (a + b));
        // Braces in Java string literals stay literal, rather than placeholders.
        System.out.println("a = {} " + a);

        a += 2;
        b = a * 2;
        enabled = !enabled;
        name += "!";
        System.out.println("a = " + a);
        System.out.println("b = " + b);
        System.out.println("enabled = " + enabled);
        System.out.println("name = " + name);
        System.out.println("copy = " + copy);
    }
}
