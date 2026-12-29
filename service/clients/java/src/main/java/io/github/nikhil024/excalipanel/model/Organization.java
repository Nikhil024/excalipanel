// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

public final class Organization extends Thing {
    public String id() {
        return read("id", String.class);
    }

    public Organization id(String value) {
        put("id", value);
        return this;
    }

    public String name() {
        return read("name", String.class);
    }

    public Organization name(String value) {
        put("name", value);
        return this;
    }

    /** Of whoever asks. */
    public Role role() {
        return read("role", Role.class);
    }

    public Organization role(Role value) {
        put("role", value);
        return this;
    }

    public Settings settings() {
        return read("settings", Settings.class);
    }

    public Organization settings(Settings value) {
        put("settings", value);
        return this;
    }
}
