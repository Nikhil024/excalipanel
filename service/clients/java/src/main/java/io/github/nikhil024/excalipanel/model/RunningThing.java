// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** Something that was found. */
public final class RunningThing extends Thing {
    /** The names under which an ingress can be reached, or the ports of a service. */
    public List<String> at() {
        return readList("at", String.class);
    }

    public RunningThing at(List<String> value) {
        put("at", value);
        return this;
    }

    /** The images of its containers, in their order. */
    public List<String> images() {
        return readList("images", String.class);
    }

    public RunningThing images(List<String> value) {
        put("images", value);
        return this;
    }

    public RunningThingKind kind() {
        return read("kind", RunningThingKind.class);
    }

    public RunningThing kind(RunningThingKind value) {
        put("kind", value);
        return this;
    }

    /** What a service or an ingress leads to, as `namespace/kind/name`. */
    public List<String> leads() {
        return readList("leads", String.class);
    }

    public RunningThing leads(List<String> value) {
        put("leads", value);
        return this;
    }

    public String name() {
        return read("name", String.class);
    }

    public RunningThing name(String value) {
        put("name", value);
        return this;
    }

    public String namespace() {
        return read("namespace", String.class);
    }

    public RunningThing namespace(String value) {
        put("namespace", value);
        return this;
    }

    /** It's turned off for now. */
    public Boolean off() {
        return read("off", Boolean.class);
    }

    public RunningThing off(Boolean value) {
        put("off", value);
        return this;
    }

    /** How many of them are ready. It isn't known from a manifest. */
    public Long ready() {
        return read("ready", Long.class);
    }

    public RunningThing ready(Long value) {
        put("ready", value);
        return this;
    }

    /** How many there are to be. */
    public Long wanted() {
        return read("wanted", Long.class);
    }

    public RunningThing wanted(Long value) {
        put("wanted", value);
        return this;
    }
}
