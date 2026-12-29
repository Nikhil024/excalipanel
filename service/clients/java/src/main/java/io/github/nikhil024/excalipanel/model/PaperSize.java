// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.annotation.JsonEnumDefaultValue;
import com.fasterxml.jackson.annotation.JsonValue;

public enum PaperSize {
    A3("a3"),
    A4("a4"),
    A5("a5"),
    LETTER("letter"),
    LEGAL("legal"),
    TABLOID("tabloid"),
    /** Something that this version of the client doesn't know yet. It can't be sent. */
    @JsonEnumDefaultValue
    UNKNOWN_TO_CLIENT(null);

    private final String word;

    PaperSize(String word) {
        this.word = word;
    }

    /** As it's written in JSON. */
    @JsonValue
    public String word() {
        if (word == null) {
            throw new IllegalStateException("There's no word for this");
        }
        return word;
    }
}
