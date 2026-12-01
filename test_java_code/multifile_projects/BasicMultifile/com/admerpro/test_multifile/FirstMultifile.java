package com.admerpro.test_multifile;

// This class also calls a method declared in another file.
public class FirstMultifile {
    public static void printMessage() {
        System.out.println("Hello from FirstMultifile");
    }

    public static int calculate(int value) {
        return SecondMutlifile.doubleValue(value);
    }
}
