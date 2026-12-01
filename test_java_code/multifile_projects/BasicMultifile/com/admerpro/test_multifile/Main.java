package com.admerpro.test_multifile;

// The entry point calls static methods from the other source files.
public class Main {
    public static void main(String[] args) {
        System.out.println("Multifile project");
        FirstMultifile.printMessage();
        SecondMutlifile.printMessage();
        int result = FirstMultifile.calculate(21);
        System.out.println("result = " + result);
    }
}
