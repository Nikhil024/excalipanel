// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** One that a landscape gets for itself. It has no picture. */
public final class NewLandscapeTechnology extends Thing {
    public String description() {
        return read("description", String.class);
    }

    public NewLandscapeTechnology description(String value) {
        put("description", value);
        return this;
    }

    public String id() {
        return read("id", String.class);
    }

    public NewLandscapeTechnology id(String value) {
        put("id", value);
        return this;
    }

    public String name() {
        return read("name", String.class);
    }

    public NewLandscapeTechnology name(String value) {
        put("name", value);
        return this;
    }

    public String url() {
        return read("url", String.class);
    }

    public NewLandscapeTechnology url(String value) {
        put("url", value);
        return this;
    }
}
