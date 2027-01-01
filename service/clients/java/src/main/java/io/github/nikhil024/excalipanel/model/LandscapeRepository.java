// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** A repository that things of the landscape are in. Where it is on somebody's computer isn't said here, ever. */
public final class LandscapeRepository extends Thing {
    /** The branch that places are in if they don't say another one. `main` if it isn't said. */
    public String branch() {
        return read("branch", String.class);
    }

    public LandscapeRepository branch(String value) {
        put("branch", value);
        return this;
    }

    public String id() {
        return read("id", String.class);
    }

    public LandscapeRepository id(String value) {
        put("id", value);
        return this;
    }

    public String name() {
        return read("name", String.class);
    }

    public LandscapeRepository name(String value) {
        put("name", value);
        return this;
    }

    /** Where it is on the web, such as `https://github.com/example/shop`. */
    public String url() {
        return read("url", String.class);
    }

    public LandscapeRepository url(String value) {
        put("url", value);
        return this;
    }
}
