// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

public final class ReplyFields extends Thing {
    public String text() {
        return read("text", String.class);
    }

    public ReplyFields text(String value) {
        put("text", value);
        return this;
    }
}
