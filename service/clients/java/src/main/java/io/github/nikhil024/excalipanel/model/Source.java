// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** Which model a link shows. */
public final class Source extends Thing {
    public String kind() {
        return read("kind", String.class);
    }

    public Source kind(String value) {
        put("kind", value);
        return this;
    }

    public String id() {
        return read("id", String.class);
    }

    public Source id(String value) {
        put("id", value);
        return this;
    }
}
