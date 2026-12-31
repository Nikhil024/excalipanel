// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** What to change of a link. What's left out stays, and null takes away a password or an end. */
public final class ChangedLink extends Thing {
    public Long ends() {
        return read("ends", Long.class);
    }

    public ChangedLink ends(Long value) {
        put("ends", value);
        return this;
    }

    public Boolean files() {
        return read("files", Boolean.class);
    }

    public ChangedLink files(Boolean value) {
        put("files", value);
        return this;
    }

    public List<String> hosts() {
        return readList("hosts", String.class);
    }

    public ChangedLink hosts(List<String> value) {
        put("hosts", value);
        return this;
    }

    public Boolean inside() {
        return read("inside", Boolean.class);
    }

    public ChangedLink inside(Boolean value) {
        put("inside", value);
        return this;
    }

    public String name() {
        return read("name", String.class);
    }

    public ChangedLink name(String value) {
        put("name", value);
        return this;
    }

    public String password() {
        return read("password", String.class);
    }

    public ChangedLink password(String value) {
        put("password", value);
        return this;
    }

    public Boolean written() {
        return read("written", Boolean.class);
    }

    public ChangedLink written(Boolean value) {
        put("written", value);
        return this;
    }
}
