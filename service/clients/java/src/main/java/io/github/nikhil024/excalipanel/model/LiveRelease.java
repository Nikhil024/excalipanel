// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** What's live of something somewhere. */
public final class LiveRelease extends Thing {
    /** How many newer versions of it are live elsewhere. */
    public Long behind() {
        return read("behind", Long.class);
    }

    public LiveRelease behind(Long value) {
        put("behind", value);
        return this;
    }

    public Named environment() {
        return read("environment", Named.class);
    }

    public LiveRelease environment(Named value) {
        put("environment", value);
        return this;
    }

    public Named object() {
        return read("object", Named.class);
    }

    public LiveRelease object(Named value) {
        put("object", value);
        return this;
    }

    public Release release() {
        return read("release", Release.class);
    }

    public LiveRelease release(Release value) {
        put("release", value);
        return this;
    }
}
