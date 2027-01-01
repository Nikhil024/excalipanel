// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** What's read of the text of a contract. */
public final class Contents extends Thing {
    /** The language with its version, such as OpenAPI 3.1.0, what it calls itself, its servers, its operations in groups, its types, and notes on what wasn't read. Without a text there's nothing in here. */
    public JsonNode contents() {
        return node("contents");
    }

    public Contents contents(JsonNode value) {
        put("contents", value);
        return this;
    }

    /** Why it can't be read, with the line if that's known. */
    public String trouble() {
        return read("trouble", String.class);
    }

    public Contents trouble(String value) {
        put("trouble", value);
        return this;
    }
}
