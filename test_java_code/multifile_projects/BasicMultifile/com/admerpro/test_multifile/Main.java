package com.admerpro.test_multifile;

import com.admerpro.test_multifile.messages.*;

// The entry point calls static methods from the other source files.
public class Main {
    public static void main(String[] args) {
        System.out.println(Messages.title());
        FirstMultifile.printMessage();
        SecondMutlifile.printMessage();
        int result = FirstMultifile.calculate(21);
        System.out.println("result = " + result);
    }
}
