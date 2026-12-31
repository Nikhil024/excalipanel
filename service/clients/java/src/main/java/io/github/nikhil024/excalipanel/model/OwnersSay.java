// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** A team that owns something that a proposal changes. */
public final class OwnersSay extends Thing {
    /** Whether one of them approved it, or made it. */
    public Boolean fine() {
        return read("fine", Boolean.class);
    }

    public OwnersSay fine(Boolean value) {
        put("fine", value);
        return this;
    }

    public String name() {
        return read("name", String.class);
    }

    public OwnersSay name(String value) {
        put("name", value);
        return this;
    }

    public String team() {
        return read("team", String.class);
    }

    public OwnersSay team(String value) {
        put("team", value);
        return this;
    }
}
