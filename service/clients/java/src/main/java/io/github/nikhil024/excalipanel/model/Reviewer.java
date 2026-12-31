// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** Somebody who was asked to look at it. */
public final class Reviewer extends Thing {
    /** Whether they said something about it as it is now. */
    public Boolean answered() {
        return read("answered", Boolean.class);
    }

    public Reviewer answered(Boolean value) {
        put("answered", value);
        return this;
    }

    public String name() {
        return read("name", String.class);
    }

    public Reviewer name(String value) {
        put("name", value);
        return this;
    }

    public String user() {
        return read("user", String.class);
    }

    public Reviewer user(String value) {
        put("user", value);
        return this;
    }
}
