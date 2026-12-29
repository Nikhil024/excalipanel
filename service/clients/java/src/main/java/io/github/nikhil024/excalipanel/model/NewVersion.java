// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

public final class NewVersion extends Thing {
    public String id() {
        return read("id", String.class);
    }

    public NewVersion id(String value) {
        put("id", value);
        return this;
    }

    public String name() {
        return read("name", String.class);
    }

    public NewVersion name(String value) {
        put("name", value);
        return this;
    }

    public String notes() {
        return read("notes", String.class);
    }

    public NewVersion notes(String value) {
        put("notes", value);
        return this;
    }
}
