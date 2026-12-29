// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** An empty one with a name, or one with what's in a project. */
public final class NewLandscape extends Thing {
    /** Needed without a project. With one, it's called this instead of what's in there. */
    public String name() {
        return read("name", String.class);
    }

    public NewLandscape name(String value) {
        put("name", value);
        return this;
    }

    /** What's in a file of the app (`.excalipanel`), with its images. */
    public JsonNode project() {
        return node("project");
    }

    public NewLandscape project(JsonNode value) {
        put("project", value);
        return this;
    }
}
