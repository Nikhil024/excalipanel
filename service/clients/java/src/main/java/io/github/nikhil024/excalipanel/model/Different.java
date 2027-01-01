// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

public final class Different extends Thing {
    /** Where it is, from the outside in: an operation or a type, a part of it, and a field. */
    public List<String> at() {
        return readList("at", String.class);
    }

    public Different at(List<String> value) {
        put("at", value);
        return this;
    }

    /** `added`, `changed` or `removed`. */
    public String how() {
        return read("how", String.class);
    }

    public Different how(String value) {
        put("how", value);
        return this;
    }

    /** `breaks`, `look` for what depends on how others use it, or `fine`. */
    public String weight() {
        return read("weight", String.class);
    }

    public Different weight(String value) {
        put("weight", value);
        return this;
    }

    public String what() {
        return read("what", String.class);
    }

    public Different what(String value) {
        put("what", value);
        return this;
    }
}
