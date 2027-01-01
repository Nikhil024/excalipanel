// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** A link for those who manage it. The address isn't in here, as nobody has it any more. */
public final class LinkInfo extends Thing {
    public Long created() {
        return read("created", Long.class);
    }

    public LinkInfo created(Long value) {
        put("created", value);
        return this;
    }

    public Long ends() {
        return read("ends", Long.class);
    }

    public LinkInfo ends(Long value) {
        put("ends", value);
        return this;
    }

    /** Whether it also has the files that are attached to these documents. */
    public Boolean files() {
        return read("files", Boolean.class);
    }

    public LinkInfo files(Boolean value) {
        put("files", value);
        return this;
    }

    public List<String> hosts() {
        return readList("hosts", String.class);
    }

    public LinkInfo hosts(List<String> value) {
        put("hosts", value);
        return this;
    }

    public String id() {
        return read("id", String.class);
    }

    public LinkInfo id(String value) {
        put("id", value);
        return this;
    }

    public Boolean inside() {
        return read("inside", Boolean.class);
    }

    public LinkInfo inside(Boolean value) {
        put("inside", value);
        return this;
    }

    public String madeBy() {
        return read("madeBy", String.class);
    }

    public LinkInfo madeBy(String value) {
        put("madeBy", value);
        return this;
    }

    public String name() {
        return read("name", String.class);
    }

    public LinkInfo name(String value) {
        put("name", value);
        return this;
    }

    public Boolean password() {
        return read("password", Boolean.class);
    }

    public LinkInfo password(Boolean value) {
        put("password", value);
        return this;
    }

    public Source source() {
        return read("source", Source.class);
    }

    public LinkInfo source(Source value) {
        put("source", value);
        return this;
    }

    public String sourceName() {
        return read("sourceName", String.class);
    }

    public LinkInfo sourceName(String value) {
        put("sourceName", value);
        return this;
    }

    /** `works`, `off` if the organization has links turned off, `ended`, or `gone` if what it's for isn't there. */
    public String state() {
        return read("state", String.class);
    }

    public LinkInfo state(String value) {
        put("state", value);
        return this;
    }

    public Scope what() {
        return read("what", Scope.class);
    }

    public LinkInfo what(Scope value) {
        put("what", value);
        return this;
    }

    /** What that's called now, if it's still there. */
    public String whatName() {
        return read("whatName", String.class);
    }

    public LinkInfo whatName(String value) {
        put("whatName", value);
        return this;
    }

    /** Whether it also has the contracts, channels and documents that are about what it shows. */
    public Boolean written() {
        return read("written", Boolean.class);
    }

    public LinkInfo written(Boolean value) {
        put("written", value);
        return this;
    }
}
