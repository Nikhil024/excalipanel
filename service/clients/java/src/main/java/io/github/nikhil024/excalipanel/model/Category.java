// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.annotation.JsonEnumDefaultValue;
import com.fasterxml.jackson.annotation.JsonValue;

/** What somebody means by it. */
public enum Category {
    COMMENT("comment"),
    IDEA("idea"),
    QUESTION("question"),
    INACCURACY("inaccuracy"),
    TODO("todo"),
    /** Something that this version of the client doesn't know yet. It can't be sent. */
    @JsonEnumDefaultValue
    UNKNOWN_TO_CLIENT(null);

    private final String word;

    Category(String word) {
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
